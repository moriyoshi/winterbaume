# winterbaume-lambda-vm-agent

The guest agent of `winterbaume-lambda-vm`. libkrun boots each Lambda microVM with it as the workload. It runs the VM's execution environments, each a container made with [youki](https://github.com/youki-dev/youki)'s `libcontainer`:

- an overlay root of the function's image ( read-only, shared ) and a private tmpfs, made read-only once its mounts are in place;
- the deployment package, if the function has one, bind-mounted read-only at `/var/task`, and a tmpfs `/tmp`;
- pid, mount, IPC, UTS, cgroup and network namespaces of its own, and a cgroup limiting memory and CPU;
- the Lambda Runtime API and the AWS endpoint on the environment's own loopback, relayed to the host over vsock ( unless the VM has the host's network, whose guest sockets go to the host anyway ).

It talks to the executor over a vsock control connection, in the protocol of `winterbaume-lambda-vm`'s `src/guest.rs`, which it compiles by path: start and kill environments, and report their console output and exits.

Each container's `config.json` starts from `oci-spec`'s defaults ( runc's mounts, masked and read-only paths, and namespaces ) and adds the environment's process, root, mounts, cgroup and limits. The agent's own system calls go through `nix`, the version `libcontainer` uses.

`libcontainer` starts containers with raw `clone` system calls, which is not safe in a process with other threads. The agent therefore creates each container from a fresh, single-threaded copy of itself ( `__create` ) and collects the container's exit status as the child subreaper.

## Build

`winterbaume-lambda-vm`'s build script builds this crate and embeds the binary, so a server build normally carries it. This crate is outside the main workspace. To build it by hand, target the host's architecture, since guests always run on that architecture:

```sh
cd crates/winterbaume-lambda-vm-agent
rustup target add aarch64-unknown-linux-musl   # or x86_64-unknown-linux-musl
cargo build --release --target aarch64-unknown-linux-musl
```

`.cargo/config.toml` links it statically against musl with `rust-lld`, so either architecture builds on any host, macOS included. `libcontainer` is used with cgroup v2 only: no systemd, no seccomp, nothing that is not Rust.

## Usage

```
winterbaume-lambda-vm-agent [TAG ...]
```

The agent mounts the virtio-fs device of each `TAG` read-only at `/mnt/TAG`, connects to vsock port 1002 of the host and serves the executor until that connection closes.
