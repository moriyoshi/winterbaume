//! The guest agent of `winterbaume-lambda-vm`.
//!
//! libkrun boots the microVM with this program as its workload.  It mounts
//! the host directories the VM shares ( the image cache, an image
//! directory ), connects to the executor over vsock and then runs the
//! execution environments the executor asks for, each a container made with
//! youki's `libcontainer`:
//!
//! - the root is an overlay of the base image ( read-only, shared by every
//!   environment of the image ) and a private tmpfs, mounted read-only once
//!   the container's mounts are in place;
//! - the deployment package is bind-mounted read-only at `/var/task`, and a
//!   tmpfs of the function's ephemeral storage size is `/tmp`;
//! - pid, mount, IPC, UTS, cgroup and network namespaces of its own, and a
//!   cgroup limiting memory to the function's `MemorySize`;
//! - the Lambda Runtime API and the AWS endpoint on the environment's own
//!   loopback, relayed by the agent to the host over vsock.
//!
//! Console output of each environment goes to the executor over the control
//! connection, so that it lands in that environment's log.
//!
//! `libcontainer` starts a container with raw `clone` system calls, which is
//! not safe in a process with other threads; the agent has several, so it
//! creates each container from a fresh copy of itself ( [`create`] ) and
//! collects the container's exit status as its child subreaper.

mod create;
mod supervisor;
mod sys;

#[path = "../../winterbaume-lambda-vm/src/guest.rs"]
#[allow(dead_code)]
mod guest;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some(create::CREATE) => create::create_main(&args[1..]),
        Some(create::DELETE) => create::delete_main(&args[1..]),
        _ => supervisor::main(&args),
    }
}
