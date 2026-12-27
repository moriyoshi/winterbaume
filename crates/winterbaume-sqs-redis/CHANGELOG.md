# Changelog

## v0.3.3 - 2026-12-28

### Fixed
- `ApproximateNumberOfMessages` counts messages that were received before and are visible again; they were in none of the counts (#104).

### Internal
- Also picks up `winterbaume-sqs` v0.3.3.

## v0.3.2 - 2026-12-01

### Internal
- Dependency-only release for `winterbaume-sqs` v0.3.2; no change to this crate's own code.

## v0.3.1 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v0.3.0 - 2026-11-25

### Fixed
- The FIFO fixes of `winterbaume-sqs` v0.3.0 in the Redis backend: deduplication scope, per-group delivery gating, `MessageGroupId`, `MessageDeduplicationId` and `SequenceNumber`, and SHA-256 content-based deduplication (#64 – #66, #74).

### Changed
- Built against `winterbaume-sqs` v0.3.0, whose `SqsBackend` it implements, so this is a breaking release.

## v0.2.2 - 2026-11-21

### Internal
- Dependency-only release for `winterbaume-sqs` v0.2.1; no change to this crate's own code.

## v0.2.1 - 2026-05-18

### Fixed
- Resolved issue in SQS-Redis backend implementation

### Documentation
- Updated documentation

## v0.2.0 - 2026-05-14

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. Redis-backed SQS storage backend for winterbaume.
