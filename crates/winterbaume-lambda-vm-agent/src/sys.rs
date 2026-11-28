//! The few system calls the agent makes itself, through `nix`.

use std::io;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;

use nix::mount::{MntFlags, MsFlags};
use nix::sys::socket::{AddressFamily, Shutdown, SockFlag, SockType, VsockAddr};
use nix::sys::wait::WaitStatus;

/// The host's vsock context id.
const VMADDR_CID_HOST: u32 = 2;

pub fn mount(
    source: &str,
    target: &str,
    fstype: Option<&str>,
    flags: MsFlags,
    data: Option<&str>,
) -> io::Result<()> {
    nix::mount::mount(Some(source), target, fstype, flags, data)
        .map_err(|e| io::Error::new(io::Error::from(e).kind(), format!("mount {target:?}: {e}")))
}

/// Detach a mount, if there is one.
pub fn unmount(target: &str) {
    let _ = nix::mount::umount2(target, MntFlags::MNT_DETACH);
}

/// Make this process the subreaper of its descendants, so that a container
/// whose creating process exits is reparented here.
pub fn become_subreaper() -> io::Result<()> {
    Ok(nix::sys::prctl::set_child_subreaper(true)?)
}

/// Wait for the child `pid`: its exit code or the signal that ended it.
pub fn wait(pid: i32) -> (Option<i32>, Option<i32>) {
    loop {
        match nix::sys::wait::waitpid(nix::unistd::Pid::from_raw(pid), None) {
            Ok(WaitStatus::Exited(_, code)) => return (Some(code), None),
            Ok(WaitStatus::Signaled(_, signal, _)) => return (None, Some(signal as i32)),
            Ok(_) | Err(nix::errno::Errno::EINTR) => {}
            Err(_) => return (None, None),
        }
    }
}

/// A pipe; both ends close on exec.
pub fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    Ok(nix::unistd::pipe2(nix::fcntl::OFlag::O_CLOEXEC)?)
}

/// Connect to vsock `port` of the host.
pub fn connect_vsock(port: u32) -> io::Result<UnixStream> {
    let fd = nix::sys::socket::socket(
        AddressFamily::Vsock,
        SockType::Stream,
        SockFlag::SOCK_CLOEXEC,
        None,
    )?;
    nix::sys::socket::connect(fd.as_raw_fd(), &VsockAddr::new(VMADDR_CID_HOST, port))?;
    // Any connected stream socket reads, writes and shuts down like this.
    Ok(UnixStream::from(fd))
}

/// Move the calling thread into a new network namespace.
pub fn unshare_network() -> io::Result<()> {
    Ok(nix::sched::unshare(nix::sched::CloneFlags::CLONE_NEWNET)?)
}

nix::ioctl_read_bad!(get_interface_flags, libc::SIOCGIFFLAGS, libc::ifreq);
nix::ioctl_write_ptr_bad!(set_interface_flags, libc::SIOCSIFFLAGS, libc::ifreq);

/// Bring the loopback interface of the current network namespace up.
pub fn loopback_up() -> io::Result<()> {
    let socket = nix::sys::socket::socket(
        AddressFamily::Inet,
        SockType::Datagram,
        SockFlag::SOCK_CLOEXEC,
        None,
    )?;
    // SAFETY: ifreq is plain data; zero is a valid value.
    let mut request: libc::ifreq = unsafe { std::mem::zeroed() };
    for (slot, byte) in request.ifr_name.iter_mut().zip(b"lo") {
        *slot = *byte as libc::c_char;
    }
    // SAFETY: request is an ifreq naming an interface; the ioctls read and
    // write its flags member.
    unsafe {
        get_interface_flags(socket.as_raw_fd(), &mut request)?;
        request.ifr_ifru.ifru_flags |= libc::IFF_UP as libc::c_short;
        set_interface_flags(socket.as_raw_fd(), &request)?;
    }
    Ok(())
}

/// Stop a listening socket: a thread blocked in `accept` on it returns.
pub fn shutdown_listener(fd: RawFd) {
    let _ = nix::sys::socket::shutdown(fd, Shutdown::Both);
}
