# Changelog

## v0.3.5 - 2026-12-28

### Internal
- Dependency-only release for `winterbaume-core` v0.3.4; no change to this crate's own code.

## v0.3.4 - 2026-12-01

### Internal
- Dependency-only release for `winterbaume-core` v0.3.3; no change to this crate's own code.

## v0.3.3 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v0.3.2 - 2026-11-25

### Internal
- Dependency-only release for `winterbaume-core` v0.3.1; no change to this crate's own code.

## v0.3.1 - 2026-11-21

### Internal
- Dependency-only release for `winterbaume-core` v0.3.0; no change to this crate's own code.

## v0.3.0 - 2026-10-27

### Fixed

- `AWS::SSM::Parameter` resources managed via CloudControl now read from and write to live SSM state, rather than maintaining a separate backing store. This ensures that parameters created or modified through the CloudControl API are immediately visible through direct SSM calls, and vice versa. (#35)

### Tests

- Expanded integration tests to cover the CloudControl/SSM parameter backing behaviour.

## v0.2.0 - 2026-05-14

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. SSM service implementation for winterbaume.
