# winterbaume-lambda-vm

Runs Lambda functions for [winterbaume](https://github.com/moriyoshi/winterbaume) in [libkrun](https://github.com/containers/libkrun) microVMs, booted from the stock AWS Lambda base images.

`KrunExecutor` is a `winterbaume_lambda::LambdaExecutor`. Plugged into `winterbaume_lambda::LambdaService` with `with_code_execution`, it makes `Invoke` run the deployed ZIP package. Each execution environment runs on the base image of the function's runtime ( `public.ecr.aws/lambda/nodejs:22`, `.../python:3.13`, `.../provided:al2023`, ... ), with the package at `/var/task`. The image's own runtime interface client runs the handler, so handler loading, the `context` object and error documents match AWS. A container-image function runs on its own image instead.

Environments are containers in shared microVMs. The guest agent of each VM runs them with [youki](https://github.com/youki-dev/youki)'s `libcontainer`, each in namespaces of its own and limited by a cgroup to its function's `MemorySize`. One VM hosts environments of any functions: a VM is started when none has room, and one left empty for the warm TTL is stopped.

```rust,no_run
use std::sync::Arc;
use winterbaume_lambda::LambdaService;
use winterbaume_lambda_vm::{KrunExecutor, KrunExecutorConfig};

let executor = KrunExecutor::new(KrunExecutorConfig::new());
let lambda = LambdaService::new().with_code_execution(Arc::new(executor));
# let _ = lambda;
```

## Requirements

- **libkrun 1.x and libkrunfw.** They are loaded at run time, not linked, so building this crate needs neither. Use `KrunExecutorConfig::with_libkrun` when the dynamic loader does not find libkrun.
- **Hardware virtualisation.** On Linux ( x86_64 or aarch64 ) you need `/dev/kvm`. On macOS ( arm64 only ) you need Hypervisor.framework, and the helper binary must carry the `com.apple.security.hypervisor` entitlement.
- **A VM helper program.** libkrun turns the calling process into the VM, so every VM is a helper process. Use the `winterbaume-lambda-vm-helper` binary of this crate, or any program that calls `winterbaume_lambda_vm::helper::helper_main()`. The executor finds the helper through `KrunExecutorConfig::with_helper`, the `WB_LAMBDA_VM_HELPER` variable, next to the running executable, or on `PATH`.
- **The guest agent.** This is a static Linux ( musl ) binary of about 3 MB, from `crates/winterbaume-lambda-vm-agent`. It is embedded zstd-compressed ( about 1.2 MB ).
  - In a repository checkout, this crate's build script builds the agent for the host's architecture and embeds it. This needs the musl Rust target of that architecture: `x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl` ( also on macOS ).
  - `WINTERBAUME_LAMBDA_VM_AGENT` embeds a prebuilt agent instead.
  - `WINTERBAUME_LAMBDA_VM_REQUIRE_AGENT=1` makes a missing agent a build error rather than a warning.
  - At run time the executor uses `KrunExecutorConfig::with_agent`, then the `WB_LAMBDA_VM_AGENT` variable, then `winterbaume-lambda-vm-agent` next to the helper or the running executable. It falls back to the embedded copy, which it writes once into its cache directory.
- **Base images.** These come from `public.ecr.aws` ( pulled anonymously on first use and cached on disk; the cache needs a case-sensitive file system ), or from an image directory given with `KrunExecutorConfig::with_image_dir`. [`oci-client`](https://crates.io/crates/oci-client) pulls them, [`oci-spec`](https://crates.io/crates/oci-spec) reads image layouts and configurations, and [`ocirender`](https://crates.io/crates/ocirender) merges their layers into the cached tree.

- **Images of container-image functions.** The registry in `ImageUri` is never contacted. They come from `<image dir>/functions/<repository>/<tag>/<arch>/`, or from the registry given with `KrunExecutorConfig::with_function_registry`, which takes the place of the host in `ImageUri`.

Whatever is missing makes `Invoke` answer with the marked stub and a reason such as `libkrun-unavailable`, `vm-unavailable` or `image-unavailable`.

## Behaviour

- **Warm reuse.** Execution environments are reused for the same function version and configuration until they have been idle for the warm TTL ( 300 s by default ). An environment that failed or timed out is discarded, and so are all environments of a function that was updated or deleted; its processes are killed, its VM stays.
- **Sizing.** `KrunExecutorConfig::with_vm_memory_mib` ( 4096 by default ) and `with_vm_vcpus` size the VMs; a function larger than a VM gets one of its own. `with_max_environments` and `with_max_environments_per_function` limit the environments.
- **File system.** The root is the base image, read-only, as an overlay private to the environment. `/tmp` is a 512 MB tmpfs of its own, which counts against its memory.
- **Network.** By default the guest has none. Each environment has its own network namespace, where the guest agent listens on the Lambda Runtime API port `127.0.0.1:9001` and, when an `AwsEndpoint` is connected, on `127.0.0.1:4566`, which becomes `AWS_ENDPOINT_URL`; it relays both over vsock to Unix sockets in a private host directory. Nothing listens on a host TCP port. `KrunExecutorConfig::with_network(true)` gives the guest the host's network instead, as the user running the emulator. The guest's loopback is then the host's, so the executor serves the Runtime API and the AWS endpoint on free ports of the host's loopback.
- **Output.** The guest agent gives each container one pipe for stdout and stderr and relays it to the executor over the control connection. Each invocation's share, framed with `START` / `END` / `REPORT`, becomes the `LogType: Tail` log ( the last 4 KB ) and is logged at debug level ( target `winterbaume_lambda_vm` ), along with the VMs' consoles. It is not written to CloudWatch Logs.
- **Architecture.** A function whose `Architectures` differs from the host's is not run unless the `lambda-run-on-host-architecture` relaxation is enabled.

## Testing

- `cargo test --features fake-helper` runs the executor end to end with `winterbaume-lambda-vm-fake-helper`. That program plays the guest agent and a Lambda runtime per environment on the host instead of booting a VM, so these tests need no hypervisor. Their image caches are in temporary directories, so on macOS `TMPDIR` must be on a case-sensitive volume.
- `tests/vm_test.rs` runs real functions in real VMs when `WB_LAMBDA_VM_TEST=1`. See the file header for the variables it reads.
