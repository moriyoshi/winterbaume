//! The agent's main process: the control connection, the environments and
//! their relays.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::create::{CREATE, DELETE, STATE_ROOT};
use crate::guest::{
    AWS_ENDPOINT_VSOCK_PORT, CONTROL_VSOCK_PORT, EnvSpec, GuestMessage, HostMessage,
    PROTOCOL_VERSION, RUNTIME_API_VSOCK_PORT, encode_base64, share_mount_point,
};
use crate::sys;
use libcontainer::oci_spec::OciSpecError;
use libcontainer::oci_spec::runtime::{
    Capabilities, Capability, LinuxBuilder, LinuxCapabilitiesBuilder, LinuxCpuBuilder,
    LinuxMemoryBuilder, LinuxNamespaceType, LinuxResourcesBuilder, MountBuilder, ProcessBuilder,
    RootBuilder, Spec, get_default_maskedpaths, get_default_mounts, get_default_namespaces,
    get_default_readonly_paths,
};
use nix::mount::MsFlags;

/// Per-environment working directories: bundle, overlay, network namespace.
const ENV_ROOT: &str = "/run/winterbaume/envs";
/// Parent cgroup of the environments, under `/sys/fs/cgroup`.
const CGROUP_PARENT: &str = "winterbaume";

/// The control connection's sending half, shared by every thread.
#[derive(Clone)]
struct Control(Arc<Mutex<UnixStream>>);

impl Control {
    fn send(&self, message: &GuestMessage) {
        let mut line = serde_json::to_vec(message).expect("messages serialise");
        line.push(b'\n');
        let mut stream = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // A lost connection ends the reader, which ends the agent.
        let _ = stream.write_all(&line);
    }

    fn log(&self, message: impl Into<String>) {
        let message = message.into();
        eprintln!("winterbaume-lambda-vm-agent: {message}");
        self.send(&GuestMessage::Log { message });
    }
}

/// What the agent keeps of a running environment.
struct Running {
    listeners: Vec<RawFd>,
}

type Environments = Arc<Mutex<HashMap<String, Running>>>;

/// `shares` are the virtio-fs tags of the host directories to mount.
pub fn main(shares: &[String]) -> ! {
    if let Err(e) = prepare(shares) {
        eprintln!("winterbaume-lambda-vm-agent: {e}");
        std::process::exit(1);
    }
    let stream = connect_control();
    let control = Control(Arc::new(Mutex::new(
        stream
            .try_clone()
            .expect("the control socket can be shared"),
    )));
    control.send(&GuestMessage::Hello {
        version: PROTOCOL_VERSION,
    });
    let environments: Environments = Arc::default();
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        match serde_json::from_str::<HostMessage>(&line) {
            Ok(HostMessage::Start(spec)) => {
                let (control, environments) = (control.clone(), environments.clone());
                std::thread::spawn(move || start(spec, control, environments));
            }
            Ok(HostMessage::Kill { id }) => kill(&id),
            Err(e) => control.log(format!("ignoring a message that cannot be read: {e}")),
        }
    }
    // The executor went away: so does the VM.
    std::process::exit(0)
}

fn prepare(shares: &[String]) -> std::io::Result<()> {
    sys::become_subreaper()?;
    // The VM's root is read-only: writable places and mount points are
    // tmpfs.
    for dir in ["/run", "/mnt"] {
        sys::mount(
            "tmpfs",
            dir,
            Some("tmpfs"),
            MsFlags::MS_NOSUID | MsFlags::MS_NODEV,
            Some("mode=755"),
        )?;
    }
    for dir in [STATE_ROOT, ENV_ROOT] {
        std::fs::create_dir_all(dir)?;
    }
    for tag in shares {
        let target = share_mount_point(tag);
        std::fs::create_dir_all(&target)?;
        sys::mount(
            tag,
            &target,
            Some("virtiofs"),
            MsFlags::MS_RDONLY | MsFlags::MS_NODEV,
            None,
        )?;
    }
    Ok(())
}

fn connect_control() -> UnixStream {
    let mut attempts = 0;
    loop {
        match sys::connect_vsock(CONTROL_VSOCK_PORT) {
            Ok(stream) => return stream,
            Err(e) if attempts < 50 => {
                attempts += 1;
                if attempts == 1 {
                    eprintln!("winterbaume-lambda-vm-agent: waiting for the executor: {e}");
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                eprintln!("winterbaume-lambda-vm-agent: cannot reach the executor: {e}");
                std::process::exit(1);
            }
        }
    }
}

fn env_dir(id: &str) -> PathBuf {
    Path::new(ENV_ROOT).join(id)
}

fn start(spec: EnvSpec, control: Control, environments: Environments) {
    let id = spec.id.clone();
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        control.send(&GuestMessage::StartFailed {
            id,
            message: "invalid environment id".to_string(),
        });
        return;
    }
    match launch(&spec) {
        Ok((pid, console, listeners)) => {
            let fds = listeners.iter().map(|(l, _)| l.as_raw_fd()).collect();
            environments
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(id.clone(), Running { listeners: fds });
            control.send(&GuestMessage::Started { id: id.clone() });
            for (listener, port) in listeners {
                let header = (port == RUNTIME_API_VSOCK_PORT).then(|| format!("{id}\n"));
                std::thread::spawn(move || serve(listener, port, header));
            }
            let output = {
                let (control, id) = (control.clone(), id.clone());
                std::thread::spawn(move || forward_output(console, &id, &control))
            };
            let (code, signal) = sys::wait(pid);
            // Everything in the container's pid namespace is gone with its
            // first process; the output ends with it.
            let _ = output.join();
            if let Some(running) = environments
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&id)
            {
                for fd in running.listeners {
                    sys::shutdown_listener(fd);
                }
            }
            cleanup(&id);
            control.send(&GuestMessage::Exited { id, code, signal });
        }
        Err(message) => {
            cleanup(&id);
            control.send(&GuestMessage::StartFailed { id, message });
        }
    }
}

type Listeners = Vec<(TcpListener, u32)>;

/// Set an environment up and start its container: its pid, the read end of
/// its console, its listeners and the vsock ports they relay to.
fn launch(spec: &EnvSpec) -> Result<(i32, OwnedFd, Listeners), String> {
    let dir = env_dir(&spec.id);
    let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
    for sub in ["upper", "work", "rootfs"] {
        std::fs::create_dir_all(dir.join(sub)).map_err(|e| format!("{}: {e}", path(sub)))?;
    }
    sys::mount(
        "overlay",
        &path("rootfs"),
        Some("overlay"),
        MsFlags::empty(),
        Some(&format!(
            "lowerdir={},upperdir={},workdir={}",
            escape_overlay(&spec.rootfs),
            escape_overlay(&path("upper")),
            escape_overlay(&path("work"))
        )),
    )
    .map_err(|e| e.to_string())?;
    if let Some(resolv) = &spec.resolv_conf {
        std::fs::write(dir.join("resolv.conf"), resolv).map_err(|e| e.to_string())?;
    }
    let listeners = network_namespace(spec, &path("netns"))?;
    oci_config(spec, &dir)
        .and_then(|config| config.save(dir.join("config.json")))
        .map_err(|e| format!("config.json: {e}"))?;

    let (console, console_writer) = sys::pipe().map_err(|e| format!("pipe: {e}"))?;
    let created = {
        let mut command = Command::new("/proc/self/exe");
        command
            .args([CREATE, &spec.id, &path("")])
            .stdin(Stdio::null())
            .stdout(Stdio::from(console_writer))
            .stderr(Stdio::piped());
        // Dropping the command closes this process's copy of the console's
        // write end, so that the console ends with the container.
        command.output()
    }
    .map_err(|e| format!("cannot run {CREATE}: {e}"))?;
    if !created.status.success() {
        return Err(String::from_utf8_lossy(&created.stderr).trim().to_string());
    }
    let pid = std::fs::read_to_string(dir.join("pid"))
        .ok()
        .and_then(|p| p.trim().parse().ok())
        .ok_or_else(|| "the container's pid was not recorded".to_string())?;
    Ok((pid, console, listeners))
}

/// Create the environment's network namespace, with loopback up and the
/// Runtime API ( and AWS endpoint ) listening in it, and pin it at `pin`.
fn network_namespace(spec: &EnvSpec, pin: &str) -> Result<Listeners, String> {
    std::fs::write(pin, b"").map_err(|e| format!("{pin}: {e}"))?;
    let (runtime_port, aws_port, pin) = (spec.runtime_port, spec.aws_port, pin.to_string());
    // A thread of its own: unshare moves only the calling thread, and the
    // sockets stay in the namespace they were made in.
    std::thread::spawn(move || -> Result<Listeners, String> {
        sys::unshare_network().map_err(|e| format!("cannot create a network namespace: {e}"))?;
        sys::loopback_up().map_err(|e| format!("cannot bring loopback up: {e}"))?;
        let mut listeners = Vec::new();
        if let Some(port) = runtime_port {
            listeners.push((listen(port)?, RUNTIME_API_VSOCK_PORT));
        }
        if let Some(port) = aws_port {
            listeners.push((listen(port)?, AWS_ENDPOINT_VSOCK_PORT));
        }
        sys::mount(
            "/proc/thread-self/ns/net",
            &pin,
            None,
            MsFlags::MS_BIND,
            None,
        )
        .map_err(|e| e.to_string())?;
        Ok(listeners)
    })
    .join()
    .map_err(|_| "the network namespace thread panicked".to_string())?
}

fn listen(port: u16) -> Result<TcpListener, String> {
    TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("cannot listen on port {port}: {e}"))
}

/// Accept connections until the listener is shut down, relaying each to
/// host vsock `port`, after `header` if there is one.
fn serve(listener: TcpListener, port: u32, header: Option<String>) {
    for connection in listener.incoming() {
        let Ok(tcp) = connection else { break };
        let header = header.clone();
        std::thread::spawn(move || relay(tcp, port, header.as_deref()));
    }
}

fn relay(tcp: TcpStream, port: u32, header: Option<&str>) {
    let Ok(mut vsock) = sys::connect_vsock(port) else {
        return;
    };
    if let Some(header) = header
        && vsock.write_all(header.as_bytes()).is_err()
    {
        return;
    }
    let (Ok(mut tcp_in), Ok(mut vsock_out)) = (tcp.try_clone(), vsock.try_clone()) else {
        return;
    };
    let up = std::thread::spawn(move || {
        let _ = std::io::copy(&mut tcp_in, &mut vsock_out);
        let _ = vsock_out.shutdown(Shutdown::Write);
    });
    let mut tcp_out = tcp;
    let _ = std::io::copy(&mut vsock, &mut tcp_out);
    let _ = tcp_out.shutdown(Shutdown::Write);
    let _ = up.join();
}

fn forward_output(console: OwnedFd, id: &str, control: &Control) {
    let mut console = std::fs::File::from(console);
    let mut buffer = vec![0u8; 16 * 1024];
    loop {
        match console.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => control.send(&GuestMessage::Output {
                id: id.to_string(),
                data: encode_base64(&buffer[..n]),
            }),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}

/// Kill every process of an environment; its waiter reports the exit.
fn kill(id: &str) {
    let path = Path::new("/sys/fs/cgroup")
        .join(CGROUP_PARENT)
        .join(id)
        .join("cgroup.kill");
    let _ = std::fs::write(path, b"1");
}

/// Remove what an environment left: its container, mounts and directory.
fn cleanup(id: &str) {
    if Path::new(STATE_ROOT).join(id).exists() {
        let _ = Command::new("/proc/self/exe")
            .args([DELETE, id])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status();
    }
    let dir = env_dir(id);
    for mount in ["rootfs", "netns"] {
        sys::unmount(&dir.join(mount).to_string_lossy());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// overlayfs separates options with `,` and lower layers with `:`.
fn escape_overlay(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        if matches!(c, ',' | ':' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// runc's default capabilities.
const CAPABILITIES: [Capability; 14] = [
    Capability::Chown,
    Capability::DacOverride,
    Capability::Fsetid,
    Capability::Fowner,
    Capability::Mknod,
    Capability::NetRaw,
    Capability::Setgid,
    Capability::Setuid,
    Capability::Setfcap,
    Capability::Setpcap,
    Capability::NetBindService,
    Capability::SysChroot,
    Capability::Kill,
    Capability::AuditWrite,
];

/// The OCI runtime configuration of an environment: `oci-spec`'s defaults
/// ( runc's mounts, masked and read-only paths, namespaces ) with the
/// environment's process, root, mounts and limits.
fn oci_config(spec: &EnvSpec, dir: &Path) -> Result<Spec, OciSpecError> {
    let path = |name: &str| dir.join(name);
    let env: Vec<String> = spec
        .env
        .iter()
        .filter(|(k, v)| !k.is_empty() && !k.contains(['=', '\0']) && !v.contains('\0'))
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    let mount = |destination: &str, typ: &str, source: PathBuf, options: &[String]| {
        MountBuilder::default()
            .destination(destination)
            .typ(typ)
            .source(source)
            .options(options.to_vec())
            .build()
    };
    let strings = |options: &[&str]| options.iter().map(|o| o.to_string()).collect::<Vec<_>>();
    let mut mounts = get_default_mounts();
    // Lambda's only writable path, as large as the ephemeral storage.
    mounts.push(mount(
        "/tmp",
        "tmpfs",
        "tmpfs".into(),
        &[
            strings(&["nosuid", "nodev", "mode=1777"]),
            vec![format!("size={}m", spec.tmp_mib.max(1))],
        ]
        .concat(),
    )?);
    if let Some(code) = &spec.code {
        mounts.push(mount(
            "/var/task",
            "bind",
            code.into(),
            &strings(&["rbind", "ro", "nosuid", "nodev"]),
        )?);
    }
    if spec.resolv_conf.is_some() {
        mounts.push(mount(
            "/etc/resolv.conf",
            "bind",
            path("resolv.conf"),
            &strings(&["bind", "ro"]),
        )?);
    }
    let capabilities: Capabilities = CAPABILITIES.into_iter().collect();
    let process = ProcessBuilder::default()
        .terminal(false)
        .args(spec.args.clone())
        .env(env)
        .cwd(&spec.cwd)
        .capabilities(
            LinuxCapabilitiesBuilder::default()
                .bounding(capabilities.clone())
                .effective(capabilities.clone())
                .permitted(capabilities)
                .inheritable(Capabilities::new())
                .ambient(Capabilities::new())
                .build()?,
        )
        .build()?;
    let mut namespaces = get_default_namespaces();
    for namespace in &mut namespaces {
        if namespace.typ() == LinuxNamespaceType::Network {
            namespace.set_path(Some(path("netns")));
        }
    }
    let memory = i64::from(spec.memory_mib.max(16)) * 1024 * 1024;
    let linux = LinuxBuilder::default()
        .namespaces(namespaces)
        .cgroups_path(format!("/{CGROUP_PARENT}/{}", spec.id))
        .resources(
            LinuxResourcesBuilder::default()
                .memory(
                    LinuxMemoryBuilder::default()
                        .limit(memory)
                        .swap(memory)
                        .build()?,
                )
                .cpu(
                    LinuxCpuBuilder::default()
                        .quota(i64::from(spec.vcpus.max(1)) * 100_000)
                        .period(100_000u64)
                        .build()?,
                )
                .build()?,
        )
        .masked_paths(get_default_maskedpaths())
        .readonly_paths(get_default_readonly_paths())
        .build()?;
    let mut config = Spec::default();
    config.set_hostname(None);
    config.set_process(Some(process));
    config.set_root(Some(
        RootBuilder::default()
            .path(path("rootfs"))
            .readonly(true)
            .build()?,
    ));
    config.set_mounts(Some(mounts));
    config.set_linux(Some(linux));
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_paths_are_escaped() {
        assert_eq!(escape_overlay("/a,b:c\\d"), "/a\\,b\\:c\\\\d");
        assert_eq!(
            escape_overlay("/mnt/cache/images/ab12/rootfs"),
            "/mnt/cache/images/ab12/rootfs"
        );
    }

    #[test]
    fn the_oci_configuration_carries_the_environment() {
        let mut spec = EnvSpec {
            id: "e1".into(),
            rootfs: "/mnt/cache/images/x/rootfs".into(),
            code: Some("/mnt/cache/run/y/code/z".into()),
            args: vec!["/bin/sh".into(), "-c".into(), "exit 0".into()],
            cwd: "/work".into(),
            env: vec![("A".into(), "1".into()), ("B=C".into(), "dropped".into())],
            memory_mib: 256,
            vcpus: 2,
            tmp_mib: 512,
            runtime_port: Some(9001),
            aws_port: None,
            resolv_conf: Some("nameserver 192.0.2.1\n".into()),
        };
        let config = oci_config(&spec, Path::new("/run/winterbaume/envs/e1")).unwrap();
        let config = serde_json::to_value(&config).unwrap();
        assert_eq!(config["process"]["env"], serde_json::json!(["A=1"]));
        assert_eq!(config["root"]["path"], "/run/winterbaume/envs/e1/rootfs");
        assert_eq!(config["root"]["readonly"], true);
        assert_eq!(config["process"]["cwd"], "/work");
        assert_eq!(config["linux"]["cgroupsPath"], "/winterbaume/e1");
        assert_eq!(
            config["linux"]["resources"]["memory"]["limit"],
            256 * 1024 * 1024
        );
        assert_eq!(config["linux"]["resources"]["cpu"]["quota"], 200_000);
        let mounts = config["mounts"].as_array().unwrap();
        let task = mounts
            .iter()
            .find(|m| m["destination"] == "/var/task")
            .unwrap();
        assert_eq!(task["source"], "/mnt/cache/run/y/code/z");
        let tmp = mounts.iter().find(|m| m["destination"] == "/tmp").unwrap();
        assert!(
            tmp["options"]
                .as_array()
                .unwrap()
                .contains(&"size=512m".into())
        );
        assert!(
            mounts
                .iter()
                .any(|m| m["destination"] == "/etc/resolv.conf")
        );

        // An image with its own code keeps its own /var/task.
        spec.code = None;
        let config = oci_config(&spec, Path::new("/run/winterbaume/envs/e1")).unwrap();
        let mounts = config.mounts().as_ref().unwrap();
        assert!(
            !mounts
                .iter()
                .any(|m| m.destination() == Path::new("/var/task"))
        );
    }
}
