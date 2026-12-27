# Changelog

## v0.3.0 - 2026-12-28

### Added
- `SfnService::with_execution` runs executions, in JSONata and JSONPath: all eight state types, `Retry`, `Catch`, variables, intrinsic functions, inline `Map`, timeouts and heartbeats, in real time. Tasks invoke Lambda functions, by `lambda:invoke`, `lambda:invoke.waitForTaskToken` or the function's ARN; a Task with any other resource fails. Without it, executions stay `RUNNING` as before (#97, #99).
- With execution on, `GetExecutionHistory` returns the events that happened, `StartSyncExecution` waits for the result, and `SendTaskSuccess`, `SendTaskFailure` and `SendTaskHeartbeat` reach the waiting Task (#97, #99).

### Changed
- Breaking: `types::Execution` has new public fields `error` and `cause`, `types::HistoryEvent` and `HistoryEventView` have `details`, `SfnError` has six more variants, and `StepFunctionsState::stop_execution` takes the error and cause (#99).

### Fixed
- The region comes from the request's signature when the host names none, so executions on a local server are no longer all in `us-east-1` (#99).

### Internal
- Also picks up `winterbaume-core` v0.3.4 and `winterbaume-sfn-asl-eval` v0.3.0.

## v0.2.4 - 2026-12-01

### Internal
- Dependency-only release for `winterbaume-core` v0.3.3 and `winterbaume-sfn-asl-eval` v0.2.1; no change to this crate's own code.

## v0.2.3 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v0.2.2 - 2026-11-25

### Internal
- Dependency-only release for `winterbaume-core` v0.3.1; no change to this crate's own code.

## v0.2.1 - 2026-11-21

### Internal
- Dependency-only release for `winterbaume-core` v0.3.0; no change to this crate's own code.

## v0.2.0 - 2026-05-14

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. Step Functions service implementation for winterbaume.
