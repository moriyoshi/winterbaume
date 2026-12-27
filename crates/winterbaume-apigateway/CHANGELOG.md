# Changelog

## v1.0.5 - 2026-12-28

### Internal
- Dependency-only release for `winterbaume-core` v0.3.4; no change to this crate's own code.

## v1.0.4 - 2026-12-01

### Internal
- Inherits the workspace lints ( `[lints] workspace = true` ), which Cargo 1.100 asks for; the workspace lints only allow, so nothing new fires (#92).
- Also picks up `winterbaume-core` v0.3.3.

## v1.0.3 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v1.0.2 - 2026-11-25

### Internal
- Dependency-only release for `winterbaume-core` v0.3.1; no change to this crate's own code.

## v1.0.1 - 2026-11-21

### Internal
- Uses the shared percent-decoders in `winterbaume-core` in place of a private copy, which already decoded UTF-8 correctly; no change in behaviour (#60).

## v0.3.0 - 2026-07-03

### Internal
- Maintenance release; no user-visible changes to this crate in this cycle.

## v0.2.0 - 2026-05-13

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-09

### Added

- Initial public release. API Gateway service implementation for winterbaume.
