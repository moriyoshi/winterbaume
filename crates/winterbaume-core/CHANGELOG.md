# Changelog

## v0.3.4 - 2026-12-28

### Added
- `DispatcherHandle`: a `RequestDispatcher` that is connected later, for services that call others and are built before the mock environment exists (#97, #99).
- `auth::extract_function_url` and `auth::FunctionUrlHost` recognise the host of a Lambda function URL, `<url-id>.lambda-url.<region>.on.aws` or the same under `.localhost` (#102, #105).

### Changed
- `MockAwsClient` sends requests to function URLs to Lambda, whatever their path, query and signature. They used to reach S3 (#102, #105).

## v0.3.3 - 2026-12-01

### Added
- `RequestDispatcher` and `MockAws::dispatcher()`: hand a request to the services of a mock environment without going through an SDK, as the Lambda executor does for functions' AWS calls (#57).
- `auth::extract_region`: the region of a request, from the endpoint host when it is an AWS one, else from the SigV4 credential scope (#57).
- `auth::CredentialScope`, `auth::credential_scope` ( from the `Authorization` header or a presigned URL's `X-Amz-Credential` ), `auth::is_signed` ( any SigV4 or SigV2 signature ) and `auth::extract_service_from_signature` (#81, #82, #93).

### Changed
- `MockAwsClient` routes a request whose host names no service by its signature: the SigV4 credential scope of the `Authorization` header (#57), else of a presigned URL (#81), else to S3, the only service that accepts anonymous and SigV2 requests (#82, #93). Such requests used to get `404 UnknownService`.

## v0.3.2 - 2026-11-27

### Fixed
- The in-process client ( `MockAws::http_client` ) delivers streaming request bodies. It copied only bodies already in memory, so a Rust SDK upload from `ByteStream::from_path` reached the service with no data; S3 stored it as an empty object without an error. A streaming body is now read to the end before the service is called, and a read error is returned as a connector I/O error (#88).

## v0.3.1 - 2026-11-25

### Added
- `Relaxation`, `Relaxations` and `UnknownRelaxation` ( the `relax` module ): named, opt-in relaxations of AWS request validation. A service crate declares its rules and takes the enabled set through `with_relaxations`; with none enabled, services refuse what AWS refuses (#77, #78).
- `auth::extract_access_key_from_headers`, the access key ID from a SigV4 `Authorization` header. The signature is not checked (#78).

## v0.3.0 - 2026-11-21

### Added
- `percent_decode_path`, a decoder for URI path segments in which `+` is a literal plus, beside the existing form and query-string decoder `percent_decode` (#60).

### Fixed
- `percent_decode`, `urldecode` and `parse_query_string` decode percent-encoded UTF-8 as UTF-8. They turned each decoded byte into its own character, so every non-ASCII value in a query string or form-encoded body was mangled ( `é` as `Ã©` ) in every service that parses requests through them (#58, #60).

### Changed
- A `%` not followed by two hexadecimal digits is kept as written. It used to be dropped together with the next two bytes, so `100%` decoded to `100` (#60).

## v0.2.0 - 2026-05-13

### Internal

- Released alongside the wider workspace v0.2.0 batch. No user-facing behaviour changes for this crate; the release republishes the crate with refreshed crates.io keyword metadata and updated API coverage data.

## v0.1.0 - 2026-05-09

### Added

- Initial public release. Core library for winterbaume - AWS service mocking for Rust.
