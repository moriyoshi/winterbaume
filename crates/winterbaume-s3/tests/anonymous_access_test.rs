//! Presigned URLs ( issue #81 ) and anonymous requests ( issue #82 ) sent to
//! a local address, as `winterbaume-server` receives them: the request is
//! routed through `MockAws::dispatcher()`, which finds the service from the
//! signature, as the server's router does.

use std::sync::Arc;
use std::time::Duration;

use aws_sdk_s3::config::BehaviorVersion;
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{ObjectOwnership, OwnershipControls, OwnershipControlsRule};
use bytes::Bytes;
use winterbaume_core::{MockAws, MockRequest, MockResponse, RequestDispatcher};
use winterbaume_s3::S3Service;

const ENDPOINT: &str = "http://127.0.0.1:4566";

struct Harness {
    client: aws_sdk_s3::Client,
    dispatcher: Arc<dyn RequestDispatcher>,
}

async fn harness(service: S3Service, region: &'static str) -> Harness {
    let mock = MockAws::builder().with_service(service).build();
    let config = aws_config::defaults(BehaviorVersion::latest())
        .http_client(mock.http_client())
        .credentials_provider(mock.credentials_provider())
        .region(aws_sdk_s3::config::Region::new(region))
        .load()
        .await;
    let client = aws_sdk_s3::Client::from_conf(
        aws_sdk_s3::config::Builder::from(&config)
            .endpoint_url(ENDPOINT)
            .force_path_style(true)
            .build(),
    );
    Harness {
        client,
        dispatcher: mock.dispatcher(),
    }
}

async fn anonymous_harness() -> Harness {
    harness(
        S3Service::new().with_anonymous_access_control(true),
        "us-east-1",
    )
    .await
}

impl Harness {
    /// Send a request without any signature.
    async fn raw(&self, method: &str, uri: &str, body: &[u8]) -> MockResponse {
        self.dispatcher
            .dispatch(MockRequest {
                method: method.to_string(),
                uri: uri.to_string(),
                headers: http::HeaderMap::new(),
                body: Bytes::copy_from_slice(body),
            })
            .await
    }

    async fn put(&self, bucket: &str, key: &str, body: &str) {
        self.client
            .put_object()
            .bucket(bucket)
            .key(key)
            .body(ByteStream::from(body.as_bytes().to_vec()))
            .send()
            .await
            .expect("put_object");
    }

    async fn bucket(&self, bucket: &str) {
        self.client
            .create_bucket()
            .bucket(bucket)
            .send()
            .await
            .expect("create_bucket");
    }

    async fn policy(&self, bucket: &str, policy: serde_json::Value) {
        self.client
            .put_bucket_policy()
            .bucket(bucket)
            .policy(policy.to_string())
            .send()
            .await
            .expect("put_bucket_policy");
    }
}

/// HTTP status and S3 error code ( `None` for a success or an empty body ).
fn outcome(response: &MockResponse) -> (u16, Option<String>) {
    let body = String::from_utf8_lossy(&response.body);
    let code = body
        .split("<Code>")
        .nth(1)
        .and_then(|rest| rest.split("</Code>").next())
        .map(str::to_string);
    (response.status, code)
}

fn denied() -> (u16, Option<String>) {
    (403, Some("AccessDenied".to_string()))
}

#[tokio::test]
async fn presigned_urls_are_routed_and_use_their_region() {
    // A bucket outside us-east-1: the presigned URL's credential scope must
    // also choose the region.
    let h = harness(S3Service::new(), "eu-west-1").await;
    h.bucket("presigned").await;
    h.put("presigned", "k.txt", "hi").await;
    let config = PresigningConfig::expires_in(Duration::from_secs(300)).unwrap();

    let get = h
        .client
        .get_object()
        .bucket("presigned")
        .key("k.txt")
        .presigned(config.clone())
        .await
        .unwrap();
    assert!(get.uri().contains("X-Amz-Credential="), "{}", get.uri());
    let response = h.raw("GET", get.uri(), b"").await;
    assert_eq!(
        response.status,
        200,
        "{}",
        String::from_utf8_lossy(&response.body)
    );
    assert_eq!(&response.body[..], b"hi");

    let put = h
        .client
        .put_object()
        .bucket("presigned")
        .key("up.txt")
        .presigned(config)
        .await
        .unwrap();
    assert_eq!(h.raw("PUT", put.uri(), b"uploaded").await.status, 200);
    let read = h
        .client
        .get_object()
        .bucket("presigned")
        .key("up.txt")
        .send()
        .await
        .unwrap();
    assert_eq!(
        read.body.collect().await.unwrap().into_bytes(),
        &b"uploaded"[..]
    );
}

#[tokio::test]
async fn presigned_urls_are_signed_requests_for_anonymous_access_control() {
    let h = anonymous_harness().await;
    h.bucket("private").await;
    h.put("private", "k", "secret").await;
    let get = h
        .client
        .get_object()
        .bucket("private")
        .key("k")
        .presigned(PresigningConfig::expires_in(Duration::from_secs(60)).unwrap())
        .await
        .unwrap();
    assert_eq!(h.raw("GET", get.uri(), b"").await.status, 200);
}

#[tokio::test]
async fn anonymous_requests_are_denied_unless_the_bucket_is_public() {
    let h = anonymous_harness().await;
    h.bucket("private").await;
    h.put("private", "k", "secret").await;

    // The requests of issue #82, and listing buckets.
    assert_eq!(
        outcome(&h.raw("GET", &format!("{ENDPOINT}/"), b"").await),
        denied()
    );
    assert_eq!(
        outcome(&h.raw("PUT", &format!("{ENDPOINT}/new-bucket"), b"").await),
        denied()
    );
    assert_eq!(
        outcome(&h.raw("GET", &format!("{ENDPOINT}/private"), b"").await),
        denied()
    );
    assert_eq!(
        outcome(&h.raw("GET", &format!("{ENDPOINT}/private/k"), b"").await),
        denied()
    );
    assert_eq!(
        outcome(&h.raw("PUT", &format!("{ENDPOINT}/private/k"), b"x").await),
        denied()
    );
    // HEAD: 403 without a body.
    let head = h.raw("HEAD", &format!("{ENDPOINT}/private/k"), b"").await;
    assert_eq!((head.status, head.body.len()), (403, 0));
    // Configuration reads are not public either.
    assert_eq!(
        outcome(
            &h.raw("GET", &format!("{ENDPOINT}/private?policy"), b"")
                .await
        ),
        denied()
    );
    // AWS says to anyone that a bucket does not exist.
    assert_eq!(
        outcome(&h.raw("GET", &format!("{ENDPOINT}/missing/k"), b"").await),
        (404, Some("NoSuchBucket".to_string()))
    );
    // Nothing was written.
    let object = h
        .client
        .get_object()
        .bucket("private")
        .key("k")
        .send()
        .await;
    assert_eq!(
        object.unwrap().body.collect().await.unwrap().into_bytes(),
        &b"secret"[..]
    );
    assert!(
        h.client
            .head_bucket()
            .bucket("new-bucket")
            .send()
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_public_bucket_policy_opens_what_it_allows() {
    let h = anonymous_harness().await;
    h.bucket("site").await;
    h.put("site", "index.html", "<html/>").await;
    h.policy(
        "site",
        serde_json::json!({
            "Version": "2012-10-17",
            "Statement": [
                {"Effect": "Allow", "Principal": "*", "Action": "s3:GetObject",
                 "Resource": "arn:aws:s3:::site/*"},
                {"Effect": "Deny", "Principal": "*", "Action": "s3:GetObject",
                 "Resource": "arn:aws:s3:::site/private/*"},
                // Statements for specific principals do not cover anonymous callers.
                {"Effect": "Allow", "Principal": {"AWS": "arn:aws:iam::123456789012:root"},
                 "Action": "s3:ListBucket", "Resource": "arn:aws:s3:::site"},
            ],
        }),
    )
    .await;
    h.put("site", "private/p", "p").await;

    let page = h
        .raw("GET", &format!("{ENDPOINT}/site/index.html"), b"")
        .await;
    assert_eq!(page.status, 200);
    assert_eq!(&page.body[..], b"<html/>");
    assert_eq!(
        outcome(
            &h.raw("GET", &format!("{ENDPOINT}/site/private/p"), b"")
                .await
        ),
        denied()
    );
    assert_eq!(
        outcome(&h.raw("GET", &format!("{ENDPOINT}/site"), b"").await),
        denied()
    );
    assert_eq!(
        outcome(&h.raw("PUT", &format!("{ENDPOINT}/site/new"), b"x").await),
        denied()
    );
    // A public object that does not exist is a 404 again.
    assert_eq!(
        outcome(&h.raw("GET", &format!("{ENDPOINT}/site/nothing"), b"").await),
        (404, Some("NoSuchKey".to_string()))
    );

    // RestrictPublicBuckets takes the public policy's effect away.
    h.client
        .put_public_access_block()
        .bucket("site")
        .public_access_block_configuration(
            aws_sdk_s3::types::PublicAccessBlockConfiguration::builder()
                .restrict_public_buckets(true)
                .build(),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(
        outcome(
            &h.raw("GET", &format!("{ENDPOINT}/site/index.html"), b"")
                .await
        ),
        denied()
    );
}

#[tokio::test]
async fn public_read_object_acls_count_only_where_acls_are_enabled() {
    let h = anonymous_harness().await;
    h.bucket("acls").await;
    h.put("acls", "k", "shared").await;
    h.client
        .put_object_acl()
        .bucket("acls")
        .key("k")
        .acl(aws_sdk_s3::types::ObjectCannedAcl::PublicRead)
        .send()
        .await
        .unwrap();
    let uri = format!("{ENDPOINT}/acls/k");
    // New buckets enforce bucket ownership: ACLs are disabled.
    assert_eq!(outcome(&h.raw("GET", &uri, b"").await), denied());

    h.client
        .put_bucket_ownership_controls()
        .bucket("acls")
        .ownership_controls(
            OwnershipControls::builder()
                .rules(
                    OwnershipControlsRule::builder()
                        .object_ownership(ObjectOwnership::ObjectWriter)
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        )
        .send()
        .await
        .unwrap();
    let response = h.raw("GET", &uri, b"").await;
    assert_eq!(response.status, 200);
    assert_eq!(&response.body[..], b"shared");
}

#[tokio::test]
async fn sigv2_and_off_by_default_requests_are_served() {
    // Without anonymous access control ( the library default ), an unsigned
    // request is served as before.
    let h = harness(S3Service::new(), "us-east-1").await;
    h.bucket("open").await;
    h.put("open", "k", "v").await;
    let response = h.raw("GET", &format!("{ENDPOINT}/open/k"), b"").await;
    assert_eq!(response.status, 200);
    assert_eq!(&response.body[..], b"v");

    // A SigV2-signed request reaches S3 and counts as signed.
    let h = anonymous_harness().await;
    h.bucket("legacy").await;
    h.put("legacy", "k", "v2").await;
    let mut headers = http::HeaderMap::new();
    headers.insert(
        http::header::AUTHORIZATION,
        "AWS AKIAIOSFODNN7EXAMPLE:c2lnbmF0dXJl".parse().unwrap(),
    );
    let response = h
        .dispatcher
        .dispatch(MockRequest {
            method: "GET".to_string(),
            uri: format!("{ENDPOINT}/legacy/k"),
            headers,
            body: Bytes::new(),
        })
        .await;
    assert_eq!(response.status, 200);
    assert_eq!(&response.body[..], b"v2");
}
