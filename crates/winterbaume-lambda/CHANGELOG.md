# Changelog

## v5.0.0 - 2026-12-28

### Added
- Function URLs run the function when code execution is on. The function gets AWS's payload format 2.0 event, and its result becomes the HTTP response, with cookies, base64 bodies and the URL's CORS settings. `AWS_IAM` needs a signed request; `NONE` needs a resource policy that lets everybody call both `lambda:InvokeFunctionUrl` and `lambda:InvokeFunction`, else the answer is 403. What cannot be run is a 501 with the stub headers (#102, #105).
- SQS event source mappings poll their queue and invoke the function, with `LambdaService::with_event_sources`. `BatchSize`, `MaximumBatchingWindowInSeconds`, `ScalingConfig.MaximumConcurrency` and `ReportBatchItemFailures` apply (#103, #104).
- Container-image functions: `FunctionImage`, `FunctionTarget::image` and `LambdaExecutor::supports_images`. Executors that do not support them keep the `image-function-unsupported` stub (#97, #99).

### Changed
- Breaking: `state::ExecutionTarget` has a new public field, `image`, so struct literals no longer compile (#99).

### Fixed
- An event source mapping keeps the version or alias of its `FunctionName`; an unknown one is refused, as is an unknown function on `UpdateEventSourceMapping` (#104).
- `CreateEventSourceMapping` returns the default `BatchSize` (#104).
- The function URL operations honour `Qualifier`, so an alias has a URL of its own, and `ListFunctionUrlConfigs` lists only the function's URLs (#105).
- `CodeSha256` of a container-image function changes with each code update, also after the function is deleted and created again (#99).

### Internal
- Also picks up `winterbaume-core` v0.3.4.

## v4.0.0 - 2026-12-01

### Added
- Code execution: `LambdaService::with_code_execution` takes a `LambdaExecutor`, which runs the deployed ZIP package on `Invoke` ( the `execution` module: `FunctionTarget`, `InvokeRequest`, `InvocationOutcome`, `CodeSource`, `StubReason`, and helpers for the function environment, `START` / `END` / `REPORT` log framing and package unpacking ). `winterbaume-lambda-vm` provides one. Unhandled errors return `X-Amz-Function-Error: Unhandled`, `LogType: Tail` returns the log, `Event` runs in the background and `DryRun` returns 204 (#48, #57).
- Every `Invoke` response says whether code ran: `x-winterbaume-lambda-execution: executed` or `stub`, and a stub adds `x-winterbaume-lambda-stub-reason` (#57).
- Code packages are kept in the service's `BlobStore` ( `LambdaService::with_vfs`, `BlobBackedService` ); snapshots carry their digests and still load the older inline shape (#57).
- The `lambda-run-on-host-architecture` relaxation ( `RUN_ON_HOST_ARCHITECTURE` ) runs functions built for the other architecture on the host's (#57).
- `CreateFunction` and `UpdateFunctionConfiguration` check `Runtime` ( the `runtimes` module ): a value outside the API's enum is a `ValidationException`, and a retired runtime past AWS's block date an `InvalidParameterValueException`; `nodejs` ( Node.js 0.10 ) is refused, for one (#57).

### Fixed
- A published version, or an alias to one, runs the code and configuration it was published with (#57).
- Requests sent to a local address take their region from the SigV4 credential scope instead of `us-east-1` (#57).

### Changed
- Breaking: `LambdaState` gains `code_packages`, and `FunctionVersion` gains `config`; both structs have only public fields, so struct literals must set them (#57).

## v3.0.1 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v3.0.0 - 2026-11-25

### Fixed
- `CreateFunction` and `UpdateFunctionConfiguration` store, and the function reads return, `VpcConfig`, `Architectures`, `EphemeralStorage`, `TracingConfig`, `LoggingConfig` and the other function settings they used to drop (#62, #73).

### Changed
- Breaking: function configuration is one API-shaped `FunctionSettings` ( `settings` ) on the stored function. It replaces eight `Option<serde_json::Value>` fields ( `vpc_config`, `dead_letter_config`, `ephemeral_storage`, `file_system_config`, `image_config`, `logging_config`, `snap_start`, `tracing_config` ) that only the Terraform converter wrote, in Terraform's shape (#73).

## v2.1.0 - 2026-11-21

### Fixed
- `AddPermission` keeps `FunctionUrlAuthType`, `InvokedViaFunctionUrl`, `SourceAccount`, `PrincipalOrgID` and `EventSourceToken` as one merged `Condition`, in the response and in `GetPolicy`. A function-URL-only grant used to read back as unconditional (#44, #55).
- Event source mappings keep `FunctionResponseTypes`, `ScalingConfig` and eleven other settings across create, get, update, list and delete; an update changes only the members it supplies (#45, #55).
- `ListEventSourceMappings` applies `FunctionName` ( name, ARN, partial or qualified ) and `EventSourceArn` (#46, #55).
- Event source mappings return `EventSourceMappingArn` and keep their creation `Tags`. `ListTags`, `TagResource` and `UntagResource` accept function, event source mapping, code signing config and capacity provider ARNs (#54, #59).
- Capacity provider operations are reachable under the API version prefix the SDK sends (#59).

### Internal
- Uses the shared percent-decoders in `winterbaume-core` in place of a private copy (#60).

## v2.0.0 - 2026-07-03

### Internal

- Maintenance release with no user-visible changes to this crate.

## v0.3.0 - 2026-05-25

### Fixed

- `Invoke` and `InvokeWithResponseStream` now honour the `Qualifier` request parameter, routing invocations to the correct function version or alias.
- `AddPermission`, `RemovePermission`, and `GetPolicy` now honour `RevisionId`, returning `PreconditionFailedException` when the revision does not match.
- `UpdateFunctionCode`, `UpdateFunctionConfiguration`, `PublishVersion`, and the layer-version policy operations now honour `RevisionId` with the same precondition semantics.

## v0.2.0 - 2026-05-14

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. Lambda service implementation for winterbaume.
