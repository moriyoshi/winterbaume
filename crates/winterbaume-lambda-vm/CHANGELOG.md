# Changelog

## v0.2.0 - 2026-12-28

### Added
- Runs `PackageType: Image` functions, with `ImageConfig` overriding the image's entry point, command and working directory. Images come from `<image dir>/functions/<repository>/<tag>/<arch>/` or from the registry given with `with_function_registry`; the registry in `ImageUri` is never contacted (#97, #99).

### Changed
- Breaking: guest protocol 2. An agent given with `WB_LAMBDA_VM_AGENT` or `--lambda-agent` must be rebuilt (#99).
- Breaking: `ImageRef` has a new field `digest`, `ImageConfig` has `architecture`, `EnvSpec` has `cwd`, and `EnvSpec.code` is optional (#99).
- Breaking: moves onto `winterbaume-lambda` v5.0.0, whose `LambdaExecutor` it implements.
- `AwsEndpoint` wraps `winterbaume_core::DispatcherHandle` (#99).

### Internal
- Also picks up `winterbaume-core` v0.3.4 and `winterbaume-lambda` v5.0.0.

## v0.1.0 - 2026-12-01

### Added
- Initial release: `KrunExecutor`, a `winterbaume_lambda::LambdaExecutor` that runs Lambda functions' execution environments as containers ( youki's `libcontainer` in a guest agent ) in shared libkrun microVMs, booted from the stock `public.ecr.aws/lambda/<runtime>` base images, with the Lambda Runtime API served on the host. Images are pulled with `oci-client` and unpacked with `ocirender`; libkrun is loaded at run time. Each environment gets its own namespaces, a cgroup limiting memory and CPU, a read-only root and a private `/tmp`; the guest has no network unless asked for, and functions' AWS calls reach the emulator through `AwsEndpoint` (#48, #57).
- The guest agent is built and embedded, zstd-compressed, by the build script from a repository checkout; a build from crates.io embeds none and looks for the agent on disk ( `WB_LAMBDA_VM_AGENT` ) (#57).
