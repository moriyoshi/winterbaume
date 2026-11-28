//! Shared microVMs: each runs the guest agent, which runs execution
//! environments as containers.
//!
//! A [`Vm`] is a helper process ( the VM ) and the Unix sockets that libkrun
//! connects to guest vsock ports: the agent's control connection, the Lambda
//! Runtime API of every environment ( each connection names its environment
//! first ), and the AWS endpoint.  With the host's network the guest's TCP
//! connections reach the host's loopback, and a guest listener would be one
//! there, shared by every VM: the Runtime API and the AWS endpoint are then
//! served on free ports of the host's loopback instead.  [`Vms`] places environments
//! in VMs by memory: an environment reserves its `MemorySize` of a VM's
//! RAM, a VM is started when none has room, and one left empty for the warm
//! TTL is stopped.

use std::collections::HashMap;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot, watch};
use winterbaume_lambda::StubReason;

use crate::config::HelperCommand;
use crate::endpoint::{AwsEndpoint, EndpointServer};
use crate::guest::{
    AWS_ENDPOINT_GUEST_PORT, AWS_ENDPOINT_VSOCK_PORT, CONTROL_VSOCK_PORT, EnvSpec, GuestMessage,
    HostMessage, PROTOCOL_VERSION, RUNTIME_API_GUEST_PORT, RUNTIME_API_VSOCK_PORT, decode_base64,
};
use crate::proto::{Forward, HelperStatus, STATUS_PREFIX, VmSpec};
use crate::runtime_api::{ConnectionHandle, RuntimeApi};

/// How long the helper may take to report its status.
const STATUS_TIMEOUT: Duration = Duration::from_secs(15);
/// How long the agent may take to connect once the VM boots.
const AGENT_TIMEOUT: Duration = Duration::from_secs(20);
/// How long the agent may take to start an environment.
const START_TIMEOUT: Duration = Duration::from_secs(60);
/// Memory a VM needs besides its environments: kernel and agent.
pub(crate) const GUEST_OVERHEAD_MIB: u32 = 128;
/// Memory an environment needs besides its cgroup limit.
const ENV_OVERHEAD_MIB: u32 = 8;
/// Console output kept per environment between invocations.
const MAX_BUFFERED_OUTPUT: usize = 1024 * 1024;

/// How an environment's runtime process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ExitInfo {
    pub code: Option<i32>,
    pub signal: Option<i32>,
}

impl ExitInfo {
    /// The VM went away under the environment.
    const LOST: Self = Self {
        code: None,
        signal: Some(9),
    };
}

/// Console output of an environment.
#[derive(Default)]
pub(crate) struct Console {
    bytes: Mutex<Vec<u8>>,
}

impl Console {
    pub(crate) fn push(&self, chunk: &[u8]) {
        let mut bytes = self.bytes.lock().unwrap_or_else(|e| e.into_inner());
        bytes.extend(chunk.iter().copied().filter(|b| *b != b'\r'));
        if bytes.len() > 2 * MAX_BUFFERED_OUTPUT {
            let excess = bytes.len() - MAX_BUFFERED_OUTPUT;
            bytes.drain(..excess);
        }
    }

    pub(crate) fn take(&self) -> Vec<u8> {
        std::mem::take(&mut *self.bytes.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// How VMs are started: everything but their size.
#[derive(Clone)]
pub(crate) struct VmTemplate {
    pub helper: HelperCommand,
    /// `vcpus`, `ram_mib` and `forwards` are set per VM.
    pub spec: VmSpec,
    pub aws: Option<AwsEndpoint>,
}

/// An environment as the VM routes to it.
struct Slot {
    runtime: ConnectionHandle,
    console: Arc<Console>,
    exit: watch::Sender<Option<ExitInfo>>,
    started: Option<oneshot::Sender<Result<(), String>>>,
}

#[derive(Default)]
struct State {
    slots: HashMap<String, Slot>,
    reserved_mib: u32,
    empty_since: Option<Instant>,
    dead: bool,
}

impl State {
    fn remove(&mut self, id: &str) -> Option<Slot> {
        self.slots.remove(id)
    }

    /// The VM is gone: every environment with it.
    fn fail_all(&mut self) {
        self.dead = true;
        for (_, mut slot) in self.slots.drain() {
            if let Some(started) = slot.started.take() {
                let _ = started.send(Err("the VM stopped".to_string()));
            }
            slot.exit.send_if_modified(|exit| {
                exit.get_or_insert(ExitInfo::LOST);
                true
            });
        }
    }
}

type SharedState = Arc<Mutex<State>>;

fn lock(state: &SharedState) -> std::sync::MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

/// One microVM.  Dropping it stops the VM.
pub(crate) struct Vm {
    capacity_mib: u32,
    vcpus: u8,
    network: bool,
    /// `AWS_ENDPOINT_URL` for the VM's environments, when there is one.
    aws_url: Option<String>,
    state: SharedState,
    control: mpsc::UnboundedSender<HostMessage>,
    pid: Option<u32>,
    next_env: AtomicU64,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    _kill: oneshot::Sender<()>,
    _endpoint: Option<EndpointServer>,
    _sockets: tempfile::TempDir,
}

impl Drop for Vm {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

impl Vm {
    /// Boot a VM of `ram_mib` and `vcpus` and wait for its agent.
    pub(crate) async fn start(
        template: &VmTemplate,
        ram_mib: u32,
        vcpus: u8,
    ) -> Result<Arc<Self>, StubReason> {
        let unavailable = |what: &str, e: std::io::Error| {
            tracing::warn!(error = %e, "{what}");
            StubReason::VmUnavailable
        };
        // Short paths: Unix socket paths are limited to about 100 bytes.
        let sockets = tempfile::Builder::new()
            .prefix("wb-lvm-")
            .tempdir_in(std::env::temp_dir())
            .map_err(|e| unavailable("cannot create the Lambda VM socket directory", e))?;
        let (runtime_path, control_path) = (
            sockets.path().join("rapi.sock"),
            sockets.path().join("ctl.sock"),
        );
        let runtime_listener = UnixListener::bind(&runtime_path)
            .map_err(|e| unavailable("cannot listen for the Lambda Runtime API", e))?;
        let control_listener = UnixListener::bind(&control_path)
            .map_err(|e| unavailable("cannot listen for the Lambda VM agent", e))?;
        let mut spec = template.spec.clone();
        spec.ram_mib = ram_mib;
        spec.vcpus = vcpus;
        spec.forwards = vec![
            Forward {
                vsock_port: RUNTIME_API_VSOCK_PORT,
                host_socket: runtime_path,
            },
            Forward {
                vsock_port: CONTROL_VSOCK_PORT,
                host_socket: control_path,
            },
        ];
        // Without the host's network the agent relays the endpoint over
        // vsock; with it, the guest's TCP connections reach the host's
        // loopback anyway ( and a guest listener would be one there too ).
        let (endpoint, aws_url) = match &template.aws {
            Some(aws) if spec.network => {
                let (server, port) = EndpointServer::bind_tcp(aws.clone())
                    .await
                    .map_err(|e| unavailable("cannot serve the AWS endpoint for Lambda", e))?;
                (Some(server), Some(format!("http://127.0.0.1:{port}")))
            }
            Some(aws) => {
                let path = sockets.path().join("aws.sock");
                let server = EndpointServer::bind(&path, aws.clone())
                    .map_err(|e| unavailable("cannot serve the AWS endpoint for Lambda", e))?;
                spec.forwards.push(Forward {
                    vsock_port: AWS_ENDPOINT_VSOCK_PORT,
                    host_socket: path,
                });
                (
                    Some(server),
                    Some(format!("http://127.0.0.1:{AWS_ENDPOINT_GUEST_PORT}")),
                )
            }
            None => (None, None),
        };
        let input = serde_json::to_vec(&spec).expect("a VM spec serialises");

        let helper = &template.helper;
        let mut child = tokio::process::Command::new(&helper.program)
            .args(&helper.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| {
                tracing::warn!(helper = %helper.program.display(), error = %e, "cannot start the Lambda VM helper");
                StubReason::VmHelperNotFound
            })?;
        let pid = child.id();
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&input).await;
            let _ = stdin.shutdown().await;
        }
        let console = Arc::new(Console::default());
        let (status_tx, mut status_rx) = watch::channel::<Option<HelperStatus>>(None);
        if let Some(stdout) = child.stdout.take() {
            tokio::spawn(read_console(stdout, console.clone(), None));
        }
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(read_console(stderr, console.clone(), Some(status_tx)));
        }
        let state: SharedState = Arc::default();
        let (exit_tx, mut exited) = watch::channel(false);
        let (kill, killed) = oneshot::channel::<()>();
        let supervisor = tokio::spawn(supervise(child, killed, exit_tx, state.clone()));

        let mut early_exit = exited.clone();
        let mut late_status = status_rx.clone();
        let _ = tokio::time::timeout(STATUS_TIMEOUT, async {
            tokio::select! {
                _ = async { status_rx.wait_for(Option::is_some).await.is_ok() } => {}
                _ = async { early_exit.wait_for(|e| *e).await.is_ok() } => {
                    // The status line may still be on its way.
                    let _ = tokio::time::timeout(
                        Duration::from_millis(500),
                        async { late_status.wait_for(Option::is_some).await.is_ok() },
                    )
                    .await;
                }
            }
        })
        .await;
        let status = status_rx.borrow().clone();
        match status {
            Some(HelperStatus::Booting) => {}
            Some(HelperStatus::Failed { reason, message }) => {
                tracing::warn!(%reason, %message, "the Lambda VM could not be started");
                return Err(match reason.as_str() {
                    "libkrun-unavailable" => StubReason::LibkrunUnavailable,
                    _ => StubReason::VmUnavailable,
                });
            }
            None => {
                let output = String::from_utf8_lossy(&console.take()).to_string();
                tracing::warn!(
                    helper = %helper.program.display(),
                    %output,
                    "the Lambda VM helper did not report a status; is it a VM helper?"
                );
                return Err(StubReason::VmHelperNotFound);
            }
        }

        // The agent connects once the guest has booted.
        let connected = tokio::time::timeout(AGENT_TIMEOUT, async {
            tokio::select! {
                accepted = control_listener.accept() => accepted.ok().map(|(stream, _)| stream),
                _ = async { exited.wait_for(|e| *e).await.is_ok() } => None,
            }
        })
        .await
        .ok()
        .flatten();
        let Some(control_stream) = connected else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            tracing::warn!(
                console = %String::from_utf8_lossy(&console.take()),
                "the Lambda VM's guest agent did not connect"
            );
            return Err(StubReason::VmUnavailable);
        };
        let (read_half, write_half) = control_stream.into_split();
        let mut lines = BufReader::new(read_half).lines();
        let hello = tokio::time::timeout(AGENT_TIMEOUT, lines.next_line()).await;
        match hello {
            Ok(Ok(Some(line))) => match serde_json::from_str::<GuestMessage>(&line) {
                Ok(GuestMessage::Hello { version }) if version == PROTOCOL_VERSION => {}
                other => {
                    tracing::warn!(
                        answer = ?other,
                        "the Lambda VM's guest agent speaks another protocol; rebuild it"
                    );
                    return Err(StubReason::VmUnavailable);
                }
            },
            _ => {
                tracing::warn!("the Lambda VM's guest agent did not say hello");
                return Err(StubReason::VmUnavailable);
            }
        }

        let (control, outgoing) = mpsc::unbounded_channel();
        let tasks = vec![
            supervisor,
            tokio::spawn(write_control(outgoing, write_half)),
            tokio::spawn(read_control(lines, state.clone())),
            tokio::spawn(route_runtime_api(runtime_listener, state.clone())),
            tokio::spawn(log_console(console, pid)),
        ];
        lock(&state).empty_since = Some(Instant::now());
        tracing::debug!(?pid, ram_mib, vcpus, "Lambda VM started");
        Ok(Arc::new(Self {
            capacity_mib: ram_mib.saturating_sub(GUEST_OVERHEAD_MIB),
            vcpus,
            network: template.spec.network,
            aws_url,
            state,
            control,
            pid,
            next_env: AtomicU64::new(1),
            tasks,
            _kill: kill,
            _endpoint: endpoint,
            _sockets: sockets,
        }))
    }

    /// The helper's process id.
    pub(crate) fn pid(&self) -> Option<u32> {
        self.pid
    }

    pub(crate) fn is_alive(&self) -> bool {
        !lock(&self.state).dead
    }

    /// Number of environments running in this VM.
    pub(crate) fn environments(&self) -> usize {
        lock(&self.state).slots.len()
    }

    /// Reserve `mib` of this VM's memory, if it has that much free.
    fn reserve(self: &Arc<Self>, mib: u32) -> Option<Reservation> {
        let mut state = lock(&self.state);
        if state.dead || state.reserved_mib + mib > self.capacity_mib {
            return None;
        }
        state.reserved_mib += mib;
        state.empty_since = None;
        Some(Reservation {
            vm: self.clone(),
            mib,
        })
    }

    fn idle_for(&self) -> Option<Duration> {
        lock(&self.state).empty_since.map(|since| since.elapsed())
    }

    /// Start an environment of `spec` ( its id and ports are assigned here )
    /// on `reservation`.
    pub(crate) async fn start_environment(
        self: &Arc<Self>,
        mut spec: EnvSpec,
        wants_aws: bool,
        reservation: Reservation,
    ) -> Result<(Environment, RuntimeApi), StubReason> {
        let id = format!("e{}", self.next_env.fetch_add(1, Ordering::Relaxed));
        // Without the host's network the agent serves the Runtime API on
        // the environment's own loopback and relays it here over vsock.
        // With it, a guest listener would be one on the host's loopback,
        // shared by every VM: the executor listens there itself instead.
        let (api, runtime_address) = if self.network {
            let (api, port) = RuntimeApi::bind_tcp().await.map_err(|e| {
                tracing::warn!(error = %e, "cannot listen for the Lambda Runtime API");
                StubReason::VmUnavailable
            })?;
            spec.runtime_port = None;
            (api, format!("127.0.0.1:{port}"))
        } else {
            spec.runtime_port = Some(RUNTIME_API_GUEST_PORT);
            (
                RuntimeApi::new(),
                format!("127.0.0.1:{RUNTIME_API_GUEST_PORT}"),
            )
        };
        spec.id = id.clone();
        spec.env.retain(|(k, _)| k != "AWS_LAMBDA_RUNTIME_API");
        spec.env
            .push(("AWS_LAMBDA_RUNTIME_API".to_string(), runtime_address));
        spec.aws_port = None;
        if wants_aws && let Some(url) = &self.aws_url {
            if !self.network {
                spec.aws_port = Some(AWS_ENDPOINT_GUEST_PORT);
            }
            // A function's own setting wins.
            if !spec.env.iter().any(|(k, _)| k == "AWS_ENDPOINT_URL") {
                spec.env.push(("AWS_ENDPOINT_URL".to_string(), url.clone()));
            }
        }
        let console = Arc::new(Console::default());
        let (exit_tx, exit) = watch::channel(None);
        let (started_tx, started) = oneshot::channel();
        {
            let mut state = lock(&self.state);
            if state.dead {
                return Err(StubReason::VmUnavailable);
            }
            state.slots.insert(
                id.clone(),
                Slot {
                    runtime: api.connections(),
                    console: console.clone(),
                    exit: exit_tx,
                    started: Some(started_tx),
                },
            );
        }
        let environment = Environment {
            vm: self.clone(),
            id: id.clone(),
            exit,
            console,
            _reservation: reservation,
        };
        if self.control.send(HostMessage::Start(spec)).is_err() {
            return Err(StubReason::VmUnavailable);
        }
        match tokio::time::timeout(START_TIMEOUT, started).await {
            Ok(Ok(Ok(()))) => Ok((environment, api)),
            Ok(Ok(Err(message))) => {
                tracing::warn!(%message, "the Lambda VM could not start an execution environment");
                Err(StubReason::VmUnavailable)
            }
            _ => {
                tracing::warn!("the Lambda VM did not start an execution environment in time");
                Err(StubReason::VmUnavailable)
            }
        }
    }
}

/// Memory of a VM held by one environment.
pub(crate) struct Reservation {
    vm: Arc<Vm>,
    mib: u32,
}

impl Reservation {
    pub(crate) fn vm(&self) -> &Arc<Vm> {
        &self.vm
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        let mut state = lock(&self.vm.state);
        state.reserved_mib = state.reserved_mib.saturating_sub(self.mib);
        if state.reserved_mib == 0 {
            state.empty_since = Some(Instant::now());
        }
    }
}

/// An environment running in a VM.  Dropping it kills its processes.
pub(crate) struct Environment {
    vm: Arc<Vm>,
    id: String,
    exit: watch::Receiver<Option<ExitInfo>>,
    console: Arc<Console>,
    _reservation: Reservation,
}

impl Drop for Environment {
    fn drop(&mut self) {
        self.kill();
    }
}

impl Environment {
    pub(crate) fn console(&self) -> &Arc<Console> {
        &self.console
    }

    pub(crate) fn exit(&self) -> watch::Receiver<Option<ExitInfo>> {
        self.exit.clone()
    }

    pub(crate) fn has_exited(&self) -> bool {
        self.exit.borrow().is_some()
    }

    pub(crate) fn vm_pid(&self) -> Option<u32> {
        self.vm.pid()
    }

    /// Kill the environment's processes; its exit is reported as usual.
    pub(crate) fn kill(&self) {
        if !self.has_exited() {
            let _ = self.vm.control.send(HostMessage::Kill {
                id: self.id.clone(),
            });
        }
    }
}

async fn supervise(
    mut child: tokio::process::Child,
    killed: oneshot::Receiver<()>,
    exited: watch::Sender<bool>,
    state: SharedState,
) {
    let status = tokio::select! {
        status = child.wait() => status.ok(),
        _ = killed => {
            let _ = child.kill().await;
            child.wait().await.ok()
        }
    };
    tracing::debug!(?status, "Lambda VM stopped");
    lock(&state).fail_all();
    exited.send_replace(true);
}

async fn write_control(
    mut outgoing: mpsc::UnboundedReceiver<HostMessage>,
    mut stream: tokio::net::unix::OwnedWriteHalf,
) {
    while let Some(message) = outgoing.recv().await {
        let mut line = serde_json::to_vec(&message).expect("messages serialise");
        line.push(b'\n');
        if stream.write_all(&line).await.is_err() {
            break;
        }
    }
}

async fn read_control(
    mut lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    state: SharedState,
) {
    while let Ok(Some(line)) = lines.next_line().await {
        let message = match serde_json::from_str::<GuestMessage>(&line) {
            Ok(message) => message,
            Err(e) => {
                tracing::debug!(error = %e, "unreadable message from the Lambda VM agent");
                continue;
            }
        };
        let mut state = lock(&state);
        match message {
            GuestMessage::Started { id } => {
                if let Some(started) = state.slots.get_mut(&id).and_then(|s| s.started.take()) {
                    let _ = started.send(Ok(()));
                }
            }
            GuestMessage::StartFailed { id, message } => {
                if let Some(mut slot) = state.remove(&id)
                    && let Some(started) = slot.started.take()
                {
                    let _ = started.send(Err(message));
                }
            }
            GuestMessage::Output { id, data } => {
                if let (Some(slot), Some(bytes)) = (state.slots.get(&id), decode_base64(&data)) {
                    slot.console.push(&bytes);
                }
            }
            GuestMessage::Exited { id, code, signal } => {
                if let Some(slot) = state.remove(&id) {
                    slot.exit.send_replace(Some(ExitInfo { code, signal }));
                }
            }
            GuestMessage::Log { message } => {
                tracing::debug!(%message, "Lambda VM agent");
            }
            GuestMessage::Hello { .. } => {}
        }
    }
    // The agent is gone, and with it every environment.
    lock(&state).fail_all();
}

/// Hand each Runtime API connection to the environment it names.
async fn route_runtime_api(listener: UnixListener, state: SharedState) {
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let state = state.clone();
        tokio::spawn(async move {
            let mut stream = stream;
            let Ok(Some(id)) =
                tokio::time::timeout(Duration::from_secs(5), read_header(&mut stream)).await
            else {
                return;
            };
            let handle = lock(&state).slots.get(&id).map(|s| s.runtime.clone());
            tracing::trace!(%id, known = handle.is_some(), "Lambda Runtime API connection");
            if let Some(handle) = handle {
                handle.serve(stream).await;
            }
        });
    }
}

/// The environment id a Runtime API connection starts with.
async fn read_header(stream: &mut UnixStream) -> Option<String> {
    let mut id = Vec::new();
    loop {
        let byte = stream.read_u8().await.ok()?;
        if byte == b'\n' {
            return String::from_utf8(id).ok();
        }
        if id.len() >= 64 {
            return None;
        }
        id.push(byte);
    }
}

/// The VM's own console ( kernel, agent ) goes to the debug log.
async fn log_console(console: Arc<Console>, pid: Option<u32>) {
    let mut interval = tokio::time::interval(Duration::from_millis(500));
    loop {
        interval.tick().await;
        let output = console.take();
        if !output.is_empty() {
            tracing::debug!(
                ?pid,
                "Lambda VM console:\n{}",
                String::from_utf8_lossy(&output)
            );
        }
    }
}

/// Copy a helper stream into the console.  On stderr the helper's status
/// line comes first and is not console output.
async fn read_console(
    mut stream: impl AsyncRead + Unpin,
    console: Arc<Console>,
    status: Option<watch::Sender<Option<HelperStatus>>>,
) {
    let mut buffer = vec![0u8; 16 * 1024];
    let mut pending_status = status.map(|tx| (tx, Vec::<u8>::new()));
    loop {
        let n = match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        let mut chunk = &buffer[..n];
        if let Some((tx, line)) = pending_status.as_mut() {
            match chunk.iter().position(|b| *b == b'\n') {
                Some(end) => {
                    line.extend_from_slice(&chunk[..=end]);
                    chunk = &chunk[end + 1..];
                    let text = String::from_utf8_lossy(line).to_string();
                    match HelperStatus::parse(&text) {
                        Some(parsed) => {
                            tx.send_replace(Some(parsed));
                        }
                        // Not a status line: it is output.
                        None => console.push(line),
                    }
                    pending_status = None;
                }
                None => {
                    line.extend_from_slice(chunk);
                    if !STATUS_PREFIX
                        .as_bytes()
                        .starts_with(&line[..line.len().min(STATUS_PREFIX.len())])
                    {
                        console.push(line);
                        pending_status = None;
                    }
                    continue;
                }
            }
        }
        console.push(chunk);
    }
}

/// The VMs of an executor.
pub(crate) struct Vms {
    template: VmTemplate,
    vm_memory_mib: u32,
    vm_vcpus: u8,
    idle_ttl: Duration,
    vms: tokio::sync::Mutex<Vec<Arc<Vm>>>,
    reaper: OnceLock<()>,
}

impl Vms {
    pub(crate) fn new(
        template: VmTemplate,
        vm_memory_mib: u32,
        vm_vcpus: u8,
        idle_ttl: Duration,
    ) -> Arc<Self> {
        Arc::new(Self {
            template,
            vm_memory_mib,
            vm_vcpus,
            idle_ttl,
            vms: tokio::sync::Mutex::new(Vec::new()),
            reaper: OnceLock::new(),
        })
    }

    /// Room for an environment of `memory_mib` and `vcpus`: in a running VM
    /// that has it, else in a new one, large enough for it.
    pub(crate) async fn place(
        self: &Arc<Self>,
        memory_mib: u32,
        vcpus: u32,
    ) -> Result<Reservation, StubReason> {
        self.ensure_reaper();
        let need = memory_mib + ENV_OVERHEAD_MIB;
        let vcpus = u8::try_from(vcpus).unwrap_or(u8::MAX);
        let mut vms = self.vms.lock().await;
        vms.retain(|vm| vm.is_alive());
        for vm in vms.iter() {
            if vm.vcpus >= vcpus
                && let Some(reservation) = vm.reserve(need)
            {
                return Ok(reservation);
            }
        }
        let ram = self.vm_memory_mib.max(need + GUEST_OVERHEAD_MIB);
        let vm = Vm::start(&self.template, ram, self.vm_vcpus.max(vcpus)).await?;
        let reservation = vm.reserve(need).ok_or(StubReason::VmUnavailable)?;
        vms.push(vm);
        Ok(reservation)
    }

    /// Stop VMs that died or stayed empty for the idle TTL.
    pub(crate) fn reap(&self) {
        let Ok(mut vms) = self.vms.try_lock() else {
            return;
        };
        let ttl = self.idle_ttl;
        vms.retain(|vm| vm.is_alive() && vm.idle_for().is_none_or(|idle| idle < ttl));
    }

    /// Running VMs and the environments in them.
    pub(crate) fn counts(&self) -> (usize, usize) {
        match self.vms.try_lock() {
            Ok(vms) => (vms.len(), vms.iter().map(|vm| vm.environments()).sum()),
            Err(_) => (0, 0),
        }
    }

    fn ensure_reaper(self: &Arc<Self>) {
        self.reaper.get_or_init(|| {
            let weak: Weak<Self> = Arc::downgrade(self);
            let period =
                (self.idle_ttl / 4).clamp(Duration::from_millis(100), Duration::from_secs(10));
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(period);
                loop {
                    interval.tick().await;
                    match weak.upgrade() {
                        Some(vms) => vms.reap(),
                        None => break,
                    }
                }
            });
        });
    }
}
