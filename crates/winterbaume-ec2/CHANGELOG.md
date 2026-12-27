# Changelog

## v1.0.5 - 2026-12-28

### Internal
- Dependency-only release for `winterbaume-core` v0.3.4 and `winterbaume-ec2-generated` v0.2.5; no change to this crate's own code.

## v1.0.4 - 2026-12-01

### Internal
- Dependency-only release for `winterbaume-core` v0.3.3 and `winterbaume-ec2-generated` v0.2.4; no change to this crate's own code.

## v1.0.3 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v1.0.2 - 2026-11-25

### Fixed
- `CreateSecurityGroup` stores the group's description. It read `Description`, but the wire name is `GroupDescription`, so every group was stored as "No description" and Terraform planned to replace every `aws_security_group` (#73).
- Form-encoded requests decode `+` as a space. The Go SDK, and so Terraform, encodes spaces that way; the Rust SDK sends `%20` (#73).

## v1.0.1 - 2026-11-21

### Internal
- Four ID filters rewritten to satisfy `clippy::needless_bool`; no change in behaviour (#55).

## v0.3.0 - 2026-05-18

### Added
- Spot instance datafeed subscription management
- Support for seven additional EC2 operations

### Changed
- **Breaking:** Image views now include kernel ID, ramdisk ID, ENA support, SR-IOV network support, TPM support, boot mode, IMDS version, location, and AMI copy metadata

### Fixed
- State persistence now correctly exposes previously missing resource attributes

### Terraform
- Improved state conversion coverage for EC2 resources

## v0.2.0 - 2026-05-14

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. EC2/VPC service implementation for winterbaume.
