# Changelog

## v0.2.1 - 2026-12-01

### Internal
- Removes the unused `serde` dependency, which Cargo 1.100 reports (#92).

## v0.2.0 - 2026-05-13

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-09

### Added

- Initial public release. Bedrock Agent flow definition JSON parser — converts serde_json::Value into a typed FlowDefinition AST.
