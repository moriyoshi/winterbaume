//! [`KrunExecutor`]: the [`LambdaExecutor`] that runs functions in microVMs.

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::sync::OnceCell;
use winterbaume_lambda::execution::{
    BoxFuture, frame_log, function_environment, log_stream_name, runtime_error,
};
use winterbaume_lambda::{
    FunctionImage, FunctionTarget, InvocationOutcome, InvokeRequest, LambdaExecutor, StubReason,
};

use crate::cache::{BaseImage, ImageCache};
use crate::config::{ArchMismatch, HelperCommand, KrunExecutorConfig};
use crate::guest::EnvSpec;
use crate::instance::{Call, Instance};
use crate::oci::{Arch, ImageConfig};
use crate::pool::{Pool, PoolKey};
use crate::proto::{HelperStatus, VmSpec, bootstrap_command};
use crate::runtimes;
use crate::vm::{VmTemplate, Vms};

/// Memory per vCPU, as Lambda allocates CPU: one vCPU at 1769 MB.
const MIB_PER_VCPU: u32 = 1769;
const MAX_VCPUS: u32 = 6;
/// Size of `/tmp`: Lambda's default ephemeral storage.
const TMP_MIB: u32 = 512;
/// `PATH` for an image that sets none.
const DEFAULT_PATH: &str = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// Runs Lambda functions in libkrun microVMs, on the stock AWS Lambda base
/// images or on their own container images.
///
/// Each execution environment is a container in a microVM that hosts
/// several, of any functions: the VM's agent runs it on its function's base
/// image with youki's `libcontainer`, limited to the function's
/// `MemorySize`.  VMs are started as environments need room and stopped
/// once empty for the warm TTL.
///
/// Execution environments are kept warm and reused for later invocations
/// of the same function version, as on AWS: module-level state survives
/// between invocations of one environment.  An environment that failed,
/// timed out, or whose function was updated or deleted is discarded.
///
/// ```no_run
/// use std::sync::Arc;
/// use winterbaume_lambda::LambdaService;
/// use winterbaume_lambda_vm::{KrunExecutor, KrunExecutorConfig};
///
/// let executor = KrunExecutor::new(
///     KrunExecutorConfig::new().with_env("AWS_ENDPOINT_URL", "http://127.0.0.1:5555"),
/// );
/// let service = LambdaService::new().with_code_execution(Arc::new(executor));
/// # let _ = service;
/// ```
pub struct KrunExecutor {
    config: KrunExecutorConfig,
    helper: Option<HelperCommand>,
    agent: Option<PathBuf>,
    embedded_agent: OnceLock<Option<PathBuf>>,
    probe: OnceCell<Result<(), StubReason>>,
    cache: OnceLock<Result<Arc<ImageCache>, StubReason>>,
    vms: OnceLock<Arc<Vms>>,
    pool: Arc<Pool>,
}

/// A function made runnable by [`KrunExecutor::prepare`].
struct Prepared {
    cache: Arc<ImageCache>,
    base: Arc<BaseImage>,
    /// The unpacked deployment package; `None` when the image has the code.
    code: Option<PathBuf>,
    /// The runtime process, and its working directory.
    args: Vec<String>,
    cwd: String,
    substituted: Option<String>,
}

impl KrunExecutor {
    pub fn new(config: KrunExecutorConfig) -> Self {
        let helper = config.helper.clone().or_else(HelperCommand::locate);
        let agent = config
            .agent
            .clone()
            .or_else(|| locate_agent(helper.as_ref()));
        let pool = Pool::new(
            config.max_environments,
            config.max_environments_per_function,
            config.warm_ttl,
        );
        Self {
            config,
            helper,
            agent,
            embedded_agent: OnceLock::new(),
            probe: OnceCell::new(),
            cache: OnceLock::new(),
            vms: OnceLock::new(),
            pool,
        }
    }

    /// The settings this executor was created with.
    pub fn config(&self) -> &KrunExecutorConfig {
        &self.config
    }

    /// Check, once, that a VM can be started here: the helper exists,
    /// libkrun loads and the hypervisor is usable.
    pub async fn probe(&self) -> Result<(), StubReason> {
        *self
            .probe
            .get_or_init(|| async {
                let Some(helper) = &self.helper else {
                    tracing::warn!(
                        "no Lambda VM helper found; set {} or install {}",
                        crate::config::HELPER_ENV,
                        crate::config::HELPER_PROGRAM
                    );
                    return Err(StubReason::VmHelperNotFound);
                };
                probe_helper(helper, self.config.libkrun.clone()).await
            })
            .await
    }

    /// Number of idle execution environments.
    pub fn idle_environments(&self) -> usize {
        self.pool.idle_count()
    }

    /// Number of microVMs running.
    pub fn running_vms(&self) -> usize {
        self.vms.get().map_or(0, |vms| vms.counts().0)
    }

    /// Number of execution environments running, idle or not.
    pub fn running_environments(&self) -> usize {
        self.vms.get().map_or(0, |vms| vms.counts().1)
    }

    /// The agent to give VMs: the configured one; else one found through
    /// `WB_LAMBDA_VM_AGENT` or next to the helper; else the one built into
    /// this binary, written once into the cache directory ( a helper other
    /// than this binary does not have it built in ).
    fn agent_path(&self) -> Option<PathBuf> {
        if let Some(path) = self.agent.as_deref().filter(|p| p.is_file()) {
            return Some(path.to_path_buf());
        }
        // An agent configured explicitly must be that one.
        if self.config.agent.is_some() {
            return None;
        }
        self.embedded_agent
            .get_or_init(|| {
                use sha2::Digest as _;
                let bytes = crate::config::embedded_agent()?;
                let dir = self
                    .config
                    .effective_cache_dir()?
                    .join(crate::cache::CACHE_FORMAT)
                    .join("agent");
                let hex: String = sha2::Sha256::digest(&bytes)[..8]
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                let path = dir.join(format!("{}-{hex}", crate::config::AGENT_PROGRAM));
                if !path.is_file() {
                    std::fs::create_dir_all(&dir).ok()?;
                    let staging = dir.join(format!(".{}", uuid::Uuid::new_v4().simple()));
                    std::fs::write(&staging, &bytes).ok()?;
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o755))
                            .ok()?;
                    }
                    if std::fs::rename(&staging, &path).is_err() {
                        let _ = std::fs::remove_file(&staging);
                    }
                }
                path.is_file().then_some(path)
            })
            .clone()
    }

    fn cache(&self) -> Result<Arc<ImageCache>, StubReason> {
        self.cache
            .get_or_init(|| {
                let Some(dir) = self.config.effective_cache_dir() else {
                    tracing::warn!("no cache directory for Lambda base images; set one");
                    return Err(StubReason::ImageCacheUnusable);
                };
                let registry = (!self.config.offline).then_some(self.config.registry.as_str());
                let function_registry = self
                    .config
                    .function_registry
                    .as_deref()
                    .filter(|_| !self.config.offline);
                ImageCache::open(&dir, registry, self.config.image_dir.as_deref())
                    .map(|cache| Arc::new(cache.with_function_registry(function_registry)))
            })
            .clone()
    }

    async fn resolve(&self, target: &FunctionTarget) -> Result<Prepared, StubReason> {
        self.probe().await?;
        if self.agent_path().is_none() {
            tracing::warn!(
                "no Lambda VM guest agent found; set {} or build {}",
                crate::config::AGENT_ENV,
                crate::config::AGENT_PROGRAM
            );
            return Err(StubReason::VmAgentNotFound);
        }
        let runtime_image = match &target.image {
            Some(_) => None,
            None => Some(runtimes::image_for(&target.runtime)?),
        };
        let wanted = Arch::from_lambda_name(&target.architecture)
            .ok_or(StubReason::ArchitectureUnsupported)?;
        let host = Arch::host().ok_or(StubReason::VmUnavailable)?;
        let substituted = if wanted == host {
            None
        } else {
            match self.config.arch_mismatch {
                ArchMismatch::Stub => return Err(StubReason::ArchitectureUnsupported),
                ArchMismatch::Native => {
                    Some(format!("{}->{}", wanted.lambda_name(), host.lambda_name()))
                }
            }
        };
        let cache = self.cache()?;
        let (base, code, args, cwd) = match (&target.image, runtime_image) {
            (Some(image), _) => {
                let base = cache
                    .function_image(&image.uri, target.code.sha256(), host)
                    .await?;
                let (args, cwd) = image_process(&base.config, image);
                (base, None, args, cwd)
            }
            (None, Some(image)) => {
                let base = cache.base_image(&target.runtime, &image, host).await?;
                let code = cache.code_dir(&target.code).await?;
                let workdir = base.config.working_dir.as_deref().unwrap_or("/var/task");
                let bootstrap: Vec<String> =
                    image.bootstrap.iter().map(|b| b.to_string()).collect();
                let args = bootstrap_command(&bootstrap, workdir);
                (base, Some(code), args, "/".to_string())
            }
            (None, None) => return Err(StubReason::UnsupportedRuntime),
        };
        Ok(Prepared {
            cache,
            base,
            code,
            args,
            cwd,
            substituted,
        })
    }

    /// The VMs, set up once the cache is known.
    fn vms(&self, cache: &ImageCache) -> Arc<Vms> {
        self.vms
            .get_or_init(|| {
                let template = VmTemplate {
                    helper: self
                        .helper
                        .clone()
                        .unwrap_or_else(|| HelperCommand::program(crate::config::HELPER_PROGRAM)),
                    spec: VmSpec {
                        libkrun: self.config.libkrun.clone(),
                        root: cache.vm_root(),
                        shares: cache.shares(),
                        vcpus: 1,
                        ram_mib: 0,
                        log_level: 0,
                        probe: false,
                        agent: self.agent_path(),
                        forwards: Vec::new(),
                        network: self.config.network,
                    },
                    aws: self.config.aws_endpoint.clone(),
                };
                Vms::new(
                    template,
                    self.config.vm_memory_mib,
                    self.config.vm_vcpus,
                    self.config.warm_ttl,
                )
            })
            .clone()
    }

    /// The environment to start for `target`, and whether it gets the AWS
    /// endpoint.
    fn env_spec(
        &self,
        target: &FunctionTarget,
        prepared: &Prepared,
    ) -> Result<(EnvSpec, bool), StubReason> {
        let mut env: BTreeMap<String, String> = prepared
            .base
            .config
            .env_pairs()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        // The agent needs one to start anything; this is Docker's.
        env.entry("PATH".to_string())
            .or_insert_with(|| DEFAULT_PATH.to_string());
        let log_stream = log_stream_name(&target.function_version);
        env.extend(function_environment(target, &self.config.env, &log_stream));
        let cpus = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1);
        let vcpus = target
            .memory_size
            .div_ceil(MIB_PER_VCPU)
            .clamp(1, MAX_VCPUS.min(cpus.max(1)));
        let guest_path = |path: &std::path::Path| {
            prepared.cache.guest_path(path).ok_or_else(|| {
                tracing::warn!(path = %path.display(), "not in a directory shared with the Lambda VMs");
                StubReason::ImageCacheUnusable
            })
        };
        let wants_aws = self
            .config
            .aws_endpoint
            .as_ref()
            .is_some_and(|endpoint| endpoint.is_connected());
        Ok((
            EnvSpec {
                // Assigned by the VM.
                id: String::new(),
                rootfs: guest_path(&prepared.base.rootfs)?,
                code: prepared.code.as_deref().map(guest_path).transpose()?,
                args: prepared.args.clone(),
                cwd: prepared.cwd.clone(),
                env: env.into_iter().collect(),
                memory_mib: target.memory_size,
                vcpus,
                tmp_mib: TMP_MIB,
                runtime_port: None,
                aws_port: None,
                resolv_conf: std::fs::read_to_string("/etc/resolv.conf").ok(),
            },
            wants_aws,
        ))
    }

    async fn run(
        &self,
        target: FunctionTarget,
        request: InvokeRequest,
    ) -> Result<InvocationOutcome, StubReason> {
        let prepared = self.resolve(&target).await?;
        if self.helper.is_none() {
            return Err(StubReason::VmHelperNotFound);
        }
        if prepared.args.is_empty() {
            let error = runtime_error(
                &request.request_id,
                "Runtime.InvalidEntrypoint",
                "the image has no entry point and no command",
            );
            let log = frame_log(
                &request.request_id,
                &target.function_version,
                b"",
                Duration::ZERO,
                target.memory_size,
            );
            return Ok(InvocationOutcome::unhandled(error, log));
        }
        let vms = self.vms(&prepared.cache);
        let (spec, wants_aws) = self.env_spec(&target, &prepared)?;
        let key = PoolKey {
            function_arn: target.function_arn.clone(),
            function_version: target.function_version.clone(),
            fingerprint: fingerprint(&spec, wants_aws),
        };
        let init_timeout = self.config.init_timeout;
        let mut lease = self
            .pool
            .acquire(key, |generation, permits| async move {
                let reservation = vms.place(spec.memory_mib, spec.vcpus).await?;
                Instance::start(
                    reservation,
                    spec,
                    wants_aws,
                    init_timeout,
                    generation,
                    permits,
                )
                .await
            })
            .await?;
        tracing::debug!(vm = ?lease.instance.vm_pid(), "Lambda invocation");
        let outcome = lease
            .instance
            .invoke(Call {
                request_id: request.request_id,
                invoked_function_arn: request.invoked_function_arn,
                payload: request.payload,
                client_context: request.client_context,
                timeout: target.timeout,
                function_version: target.function_version,
                memory_size: target.memory_size,
            })
            .await;
        self.pool.release(lease);
        Ok(outcome.with_architecture_substituted(prepared.substituted))
    }
}

impl LambdaExecutor for KrunExecutor {
    fn supports_images(&self) -> bool {
        true
    }

    fn prepare<'a>(&'a self, target: &'a FunctionTarget) -> BoxFuture<'a, Result<(), StubReason>> {
        Box::pin(async move { self.resolve(target).await.map(|_| ()) })
    }

    fn invoke<'a>(
        &'a self,
        target: FunctionTarget,
        request: InvokeRequest,
    ) -> BoxFuture<'a, Result<InvocationOutcome, StubReason>> {
        Box::pin(self.run(target, request))
    }

    fn retire<'a>(&'a self, function_arn: &'a str) -> BoxFuture<'a, ()> {
        self.pool.retire(function_arn);
        Box::pin(async {})
    }
}

/// The process of a container-image function and its working directory: the
/// image's `ENTRYPOINT`, `CMD` and `WORKDIR`, each replaced by its override in
/// the function's `ImageConfig` if there is one.
fn image_process(config: &ImageConfig, image: &FunctionImage) -> (Vec<String>, String) {
    fn or<'a>(own: &'a [String], theirs: &'a [String]) -> &'a [String] {
        if own.is_empty() { theirs } else { own }
    }
    let args = [
        or(&image.entry_point, &config.entrypoint),
        or(&image.command, &config.cmd),
    ]
    .concat();
    let cwd = image
        .working_directory
        .as_deref()
        .or(config.working_dir.as_deref())
        .unwrap_or("/");
    let cwd = if cwd.starts_with('/') {
        cwd.to_string()
    } else {
        format!("/{cwd}")
    };
    (args, cwd)
}

/// Everything an environment is started with, except what differs between
/// environments of one function: its id, ports and log stream name.
fn fingerprint(spec: &EnvSpec, aws_endpoint: bool) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    aws_endpoint.hash(&mut hasher);
    spec.rootfs.hash(&mut hasher);
    spec.code.hash(&mut hasher);
    spec.args.hash(&mut hasher);
    spec.cwd.hash(&mut hasher);
    spec.memory_mib.hash(&mut hasher);
    spec.vcpus.hash(&mut hasher);
    spec.tmp_mib.hash(&mut hasher);
    for (k, v) in &spec.env {
        if k != "AWS_LAMBDA_LOG_STREAM_NAME" {
            k.hash(&mut hasher);
            v.hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// The guest agent from [`crate::config::AGENT_ENV`], or next to the helper
/// program or the running executable.
fn locate_agent(helper: Option<&HelperCommand>) -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os(crate::config::AGENT_ENV).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(explicit));
    }
    let beside = |program: &std::path::Path| {
        program
            .parent()
            .map(|dir| dir.join(crate::config::AGENT_PROGRAM))
            .filter(|p| p.is_file())
    };
    helper
        .and_then(|h| beside(&h.program))
        .or_else(|| std::env::current_exe().ok().and_then(|exe| beside(&exe)))
}

/// Run the helper in probe mode.
async fn probe_helper(helper: &HelperCommand, libkrun: Option<PathBuf>) -> Result<(), StubReason> {
    use tokio::io::AsyncWriteExt;
    let mut child = tokio::process::Command::new(&helper.program)
        .args(&helper.args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| {
            tracing::warn!(helper = %helper.program.display(), error = %e, "cannot start the Lambda VM helper");
            StubReason::VmHelperNotFound
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        let spec = serde_json::to_vec(&VmSpec::probe(libkrun)).expect("a VM spec serialises");
        let _ = stdin.write_all(&spec).await;
        let _ = stdin.shutdown().await;
    }
    let output = tokio::time::timeout(Duration::from_secs(15), child.wait_with_output())
        .await
        .map_err(|_| StubReason::VmHelperNotFound)?
        .map_err(|_| StubReason::VmHelperNotFound)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let status = stderr.lines().find_map(HelperStatus::parse);
    match status {
        Some(HelperStatus::Booting) => Ok(()),
        Some(HelperStatus::Failed { reason, message }) => {
            tracing::warn!(%reason, %message, "Lambda functions cannot run in microVMs here");
            Err(match reason.as_str() {
                "libkrun-unavailable" => StubReason::LibkrunUnavailable,
                _ => StubReason::VmUnavailable,
            })
        }
        None => {
            tracing::warn!(
                helper = %helper.program.display(),
                output = %stderr,
                "the program is not a Lambda VM helper"
            );
            Err(StubReason::VmHelperNotFound)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_configuration_overrides_the_image_setting_by_setting() {
        let strings = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let config = ImageConfig {
            entrypoint: strings(&["/entry", "-x"]),
            cmd: strings(&["app.handler"]),
            working_dir: Some("/var/task".to_string()),
            ..Default::default()
        };
        let mut image = FunctionImage::new("app:v1");
        assert_eq!(
            image_process(&config, &image),
            (
                strings(&["/entry", "-x", "app.handler"]),
                "/var/task".into()
            )
        );
        image.command = strings(&["other.handler"]);
        image.working_directory = Some("srv".to_string());
        assert_eq!(
            image_process(&config, &image),
            (strings(&["/entry", "-x", "other.handler"]), "/srv".into())
        );
        image.entry_point = strings(&["/bin/other"]);
        assert_eq!(
            image_process(&config, &image).0,
            ["/bin/other", "other.handler"]
        );
        assert_eq!(
            image_process(&ImageConfig::default(), &FunctionImage::new("app:v1")),
            (Vec::new(), "/".to_string())
        );
    }
}
