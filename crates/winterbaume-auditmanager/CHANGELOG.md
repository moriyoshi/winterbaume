# Changelog

## v0.2.5 - 2026-12-28

### Internal
- Dependency-only release for `winterbaume-core` v0.3.4; no change to this crate's own code.

## v0.2.4 - 2026-12-01

### Internal
- Inherits the workspace lints ( `[lints] workspace = true` ), which Cargo 1.100 asks for; the workspace lints only allow, so nothing new fires (#92).
- Also picks up `winterbaume-core` v0.3.3.

## v0.2.3 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v0.2.2 - 2026-11-25

### Internal
- Dependency-only release for `winterbaume-core` v0.3.1; no change to this crate's own code.

## v0.2.1 - 2026-11-21

### Fixed
- Percent-encoded UTF-8 in request paths, query strings and form bodies is decoded as UTF-8. The private decoder this crate carried turned each byte into its own character, so non-ASCII names and values were stored mangled ( `é` as `Ã©` ). A `%` not followed by two hexadecimal digits is now kept as written; it used to be dropped with the two bytes after it. The crate now uses the shared decoders in `winterbaume-core` (#58, #60).

## v0.2.0 - 2026-05-13

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. Audit Manager service implementation for winterbaume.
