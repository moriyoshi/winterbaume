# Changelog

## v0.2.6 - 2026-12-28

### Internal
- Dependency-only release for `winterbaume-core` v0.3.4; no change to this crate's own code.

## v0.2.5 - 2026-12-01

### Internal
- Dependency-only release for `winterbaume-core` v0.3.3; no change to this crate's own code.

## v0.2.4 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v0.2.3 - 2026-11-25

### Internal
- Dependency-only release for `winterbaume-core` v0.3.1; no change to this crate's own code.

## v0.2.2 - 2026-11-21

### Fixed
- Percent-encoded ARNs, names and tag keys are fully decoded. The crate decoded only `%3A` and `%2F` ( and in places `%20` ), so any other escape, including every non-ASCII character, was stored still encoded. It now uses the shared decoders in `winterbaume-core` (#58, #60).

## v0.2.1 - 2026-08-17

### Documentation

- README updated with a fakecloud comparison column in the API coverage table.

### Internal

- Resolved clippy warnings introduced by toolchain drift (PR #21).

## v0.2.0 - 2026-05-13

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. AWS Fault Injection Simulator service implementation for winterbaume.
