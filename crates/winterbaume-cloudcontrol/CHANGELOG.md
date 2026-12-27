# Changelog

## v1.2.4 - 2026-12-28

### Internal
- Dependency-only release for `winterbaume-core` v0.3.4, `winterbaume-cloudfront` v1.1.4 and `winterbaume-ssm` v0.3.5; no change to this crate's own code.

## v1.2.3 - 2026-12-01

### Internal
- Dependency-only release for `winterbaume-core` v0.3.3, `winterbaume-cloudfront` v1.1.3 and `winterbaume-ssm` v0.3.4; no change to this crate's own code.

## v1.2.2 - 2026-11-27

### Internal
- Dependency-only release for `winterbaume-core` v0.3.2; no change to this crate's own code.

## v1.2.1 - 2026-11-25

### Internal
- Dependency-only release for `winterbaume-core` v0.3.1; no change to this crate's own code.

## v1.2.0 - 2026-11-21

### Added
- `CloudControlService::with_cloudfront_service`, linking Cloud Control to a shared `CloudFrontService` (#40).

### Fixed
- `AWS::CloudFront::ResponseHeadersPolicy` and `AWS::CloudFront::Function` are backed by live CloudFront state, so they are visible through the CloudFront API and `GetResource` matches AWS: read-only `Id` and `LastModifiedTime`, unset `SecurityHeadersConfig` members as `{}`, `FunctionARN` as the identifier, `Stage`, and no write-only `AutoPublish`. `UpdateResource` applies patches at any depth and validates the result against the resource schema, as AWS does (#37, #38, #40).

## v1.1.0 - 2026-10-27

### Fixed
- `AWS::SSM::Parameter` resources managed through the Cloud Control API are now backed by live SSM state, so parameters written via Cloud Control are immediately visible to SSM API clients and vice versa.

### Tests
- Added integration tests for `AWS::SSM::Parameter` round-trips through the Cloud Control API.

### Documentation
- Added a FakeCloud comparison column to the README coverage table.

## v1.0.1 - 2026-06-04

### Fixed

- Applied CFN resource-type schema shaping for `AWS::ElasticLoadBalancingV2::Listener`, `AWS::ElasticLoadBalancingV2::LoadBalancer`, and `AWS::ElasticLoadBalancingV2::TargetGroup` in `GetResource` responses, ensuring returned `Properties` conform to the CloudFormation schema for each type.

## v0.3.0 - 2026-06-04

### Fixed

- `GetResource` now returns properly shaped `Properties` for `AWS::DynamoDB::Table`, `AWS::ECS::Cluster`, and `AWS::KMS::Key` resource types. Previously, response bodies were passed through unmodified from the underlying service, which could omit or mis-name fields required by the CloudFormation resource-type contract. Each resource type now has a dedicated CFN schema shaper that remaps and filters the service response to match the expected shape.

### Tests

- Added integration and scenario tests covering per-resource-type `GetResource` property shaping for `AWS::DynamoDB::Table`, `AWS::ECS::Cluster`, and `AWS::KMS::Key`, asserting content-level correctness of the returned `Properties` object rather than merely checking HTTP status.

## v0.2.0 - 2026-05-13

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-10

### Added

- Initial public release. Cloud Control API service implementation for winterbaume.
