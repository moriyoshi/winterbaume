//! Creating and deleting containers, each in a single-threaded process of
//! its own ( see the crate documentation ).

use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};

use libcontainer::container::Container;
use libcontainer::container::builder::ContainerBuilder;
use libcontainer::syscall::syscall::SyscallType;

/// `agent __create <id> <bundle>`: create and start the container of the
/// OCI bundle, with this process's stdout as the container's stdout and
/// stderr, and write its pid to `<bundle>/pid`.  Errors go to stderr.
pub const CREATE: &str = "__create";
/// `agent __delete <id>`: delete the container's state and cgroup.
pub const DELETE: &str = "__delete";

/// Where libcontainer keeps container state.
pub const STATE_ROOT: &str = "/run/winterbaume/containers";

pub fn create_main(args: &[String]) -> ! {
    let [id, bundle] = args else {
        eprintln!("usage: {CREATE} ID BUNDLE");
        std::process::exit(2);
    };
    match create(id, Path::new(bundle)) {
        Ok(()) => std::process::exit(0),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1)
        }
    }
}

fn create(id: &str, bundle: &Path) -> Result<(), String> {
    let stdout = console()?;
    let stderr = console()?;
    let stdin = std::fs::File::open("/dev/null").map_err(|e| format!("/dev/null: {e}"))?;
    let (mut container, _) = ContainerBuilder::new(id.to_string(), SyscallType::Linux)
        .with_root_path(STATE_ROOT)
        .map_err(|e| format!("container state: {e}"))?
        .with_stdin(OwnedFd::from(stdin))
        .with_stdout(stdout)
        .with_stderr(stderr)
        .as_init(bundle)
        .with_systemd(false)
        .with_detach(true)
        .build()
        .map_err(|e| format!("cannot create the container: {e}"))?;
    let pid = container
        .pid()
        .ok_or_else(|| "the container has no process".to_string())?;
    container
        .start()
        .map_err(|e| format!("cannot start the container: {e}"))?;
    std::fs::write(bundle.join("pid"), pid.as_raw().to_string())
        .map_err(|e| format!("cannot record the container's pid: {e}"))
}

pub fn delete_main(args: &[String]) -> ! {
    let [id] = args else {
        eprintln!("usage: {DELETE} ID");
        std::process::exit(2);
    };
    let root: PathBuf = Path::new(STATE_ROOT).join(id);
    let result = Container::load(root)
        .map_err(|e| e.to_string())
        .and_then(|mut container| container.delete(true).map_err(|e| e.to_string()));
    match result {
        Ok(()) => std::process::exit(0),
        Err(message) => {
            eprintln!("cannot delete container {id}: {message}");
            std::process::exit(1)
        }
    }
}

/// A new descriptor for the console ( standard output ): close-on-exec and
/// never one of 0 to 2, which the container's stdio takes.
fn console() -> Result<OwnedFd, String> {
    std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .map_err(|e| format!("cannot duplicate the console: {e}"))
}
