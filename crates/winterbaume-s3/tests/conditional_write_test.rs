//! Conditional writes ( `If-None-Match: *`, `If-Match: <etag>` ) on
//! PutObject, CopyObject and CompleteMultipartUpload.
//!
//! S3 documents them as atomic: "If multiple conditional writes or copies
//! occur for the same object name, the first write operation to finish
//! succeeds. Amazon S3 then fails subsequent writes with a 412 Precondition
//! Failed response." `If-Match` on a key without a current version ( none, or
//! a delete marker ) is `404 Not Found`.
//! <https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html>

use aws_sdk_s3::config::BehaviorVersion;
use aws_sdk_s3::error::{ProvideErrorMetadata, SdkError};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{
    BucketVersioningStatus, CompletedMultipartUpload, CompletedPart, VersioningConfiguration,
};
use winterbaume_core::{FsVfs, MockAws};
use winterbaume_s3::S3Service;

async fn make_s3_client() -> aws_sdk_s3::Client {
    client_for(S3Service::new()).await
}

async fn client_for(service: S3Service) -> aws_sdk_s3::Client {
    let mock = MockAws::builder().with_service(service).build();
    let config = aws_config::defaults(BehaviorVersion::latest())
        .http_client(mock.http_client())
        .credentials_provider(mock.credentials_provider())
        .region(aws_sdk_s3::config::Region::new("us-east-1"))
        .load()
        .await;
    aws_sdk_s3::Client::new(&config)
}

/// A blob store on disk, as the server uses with a data directory. Blob
/// writes then yield to the runtime, which is what widened the window between
/// checking a condition and committing the object enough for concurrent
/// writers to slip through.
struct DiskStore(std::path::PathBuf);

impl DiskStore {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "winterbaume-s3-conditional-{}",
            uuid::Uuid::new_v4().simple()
        ));
        Self(dir)
    }

    fn service(&self) -> S3Service {
        S3Service::with_vfs(std::sync::Arc::new(FsVfs::new(&self.0).unwrap()))
    }
}

impl Drop for DiskStore {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The HTTP status and error code of a failed call.
fn failure<E: ProvideErrorMetadata, R: std::fmt::Debug>(
    err: &SdkError<E, R>,
    status: impl Fn(&R) -> u16,
) -> (u16, String) {
    let code = err
        .as_service_error()
        .and_then(|e| e.code())
        .unwrap_or_default()
        .to_string();
    let status = err.raw_response().map(&status).unwrap_or_default();
    (status, code)
}

fn http_status(raw: &aws_sdk_s3::config::http::HttpResponse) -> u16 {
    raw.status().as_u16()
}

/// Tally of concurrent attempts: successes, and failures by (status, code).
#[derive(Debug, Default)]
struct Outcomes {
    succeeded: usize,
    failed: std::collections::BTreeMap<(u16, String), usize>,
}

/// Run `attempts` PutObject calls at once, each built by `request`.
async fn race_puts(
    attempts: usize,
    request: impl Fn(usize) -> aws_sdk_s3::operation::put_object::builders::PutObjectFluentBuilder,
) -> Outcomes {
    let start = std::sync::Arc::new(tokio::sync::Barrier::new(attempts));
    let mut tasks = tokio::task::JoinSet::new();
    for i in 0..attempts {
        let call = request(i);
        let start = start.clone();
        tasks.spawn(async move {
            start.wait().await;
            call.send().await
        });
    }
    let mut outcomes = Outcomes::default();
    while let Some(result) = tasks.join_next().await {
        match result.unwrap() {
            Ok(_) => outcomes.succeeded += 1,
            Err(err) => {
                *outcomes
                    .failed
                    .entry(failure(&err, http_status))
                    .or_default() += 1
            }
        }
    }
    outcomes
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn concurrent_creates_with_if_none_match_have_one_winner() {
    creates_have_one_winner(&make_s3_client().await).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn concurrent_creates_on_disk_have_one_winner() {
    let store = DiskStore::new();
    creates_have_one_winner(&client_for(store.service()).await).await;
}

async fn creates_have_one_winner(client: &aws_sdk_s3::Client) {
    client.create_bucket().bucket("race").send().await.unwrap();

    for round in 0..10 {
        let key = format!("lock-{round}");
        let outcomes = race_puts(16, |i| {
            client
                .put_object()
                .bucket("race")
                .key(&key)
                .if_none_match("*")
                .body(ByteStream::from(format!("writer {i}").into_bytes()))
        })
        .await;
        assert_eq!(outcomes.succeeded, 1, "round {round}: {outcomes:?}");
        assert_eq!(
            outcomes
                .failed
                .get(&(412, "PreconditionFailed".to_string())),
            Some(&15),
            "round {round}: {outcomes:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn concurrent_compare_and_swap_with_if_match_has_one_winner() {
    compare_and_swap_has_one_winner(&make_s3_client().await).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn concurrent_compare_and_swap_on_disk_has_one_winner() {
    let store = DiskStore::new();
    compare_and_swap_has_one_winner(&client_for(store.service()).await).await;
}

async fn compare_and_swap_has_one_winner(client: &aws_sdk_s3::Client) {
    client.create_bucket().bucket("cas").send().await.unwrap();

    for round in 0..10 {
        let key = format!("counter-{round}");
        let initial = client
            .put_object()
            .bucket("cas")
            .key(&key)
            .body(ByteStream::from_static(b"0"))
            .send()
            .await
            .unwrap();
        let etag = initial.e_tag().unwrap().to_string();

        let outcomes = race_puts(12, |i| {
            client
                .put_object()
                .bucket("cas")
                .key(&key)
                .if_match(&etag)
                .body(ByteStream::from(format!("writer {i}").into_bytes()))
        })
        .await;
        assert_eq!(outcomes.succeeded, 1, "round {round}: {outcomes:?}");
        assert_eq!(
            outcomes
                .failed
                .get(&(412, "PreconditionFailed".to_string())),
            Some(&11),
            "round {round}: {outcomes:?}"
        );

        // The winner's body is what is stored.
        let current = client
            .get_object()
            .bucket("cas")
            .key(&key)
            .send()
            .await
            .unwrap();
        let body = current.body.collect().await.unwrap().into_bytes();
        assert!(body.starts_with(b"writer "), "round {round}: {body:?}");
    }
}

#[tokio::test]
async fn if_match_on_a_missing_key_is_no_such_key() {
    let client = make_s3_client().await;
    client
        .create_bucket()
        .bucket("absent")
        .send()
        .await
        .unwrap();

    let err = client
        .put_object()
        .bucket("absent")
        .key("nothing-here")
        .if_match("\"deadbeef\"")
        .body(ByteStream::from_static(b"x"))
        .send()
        .await
        .expect_err("If-Match on a missing key must fail");
    assert_eq!(failure(&err, http_status), (404, "NoSuchKey".to_string()));

    // A copy onto a missing key, too.
    client
        .put_object()
        .bucket("absent")
        .key("source")
        .body(ByteStream::from_static(b"source"))
        .send()
        .await
        .unwrap();
    let err = client
        .copy_object()
        .bucket("absent")
        .key("nothing-here")
        .copy_source("absent/source")
        .if_match("\"deadbeef\"")
        .send()
        .await
        .expect_err("If-Match on a missing copy destination must fail");
    assert_eq!(failure(&err, http_status), (404, "NoSuchKey".to_string()));

    // And completing a multipart upload onto one.
    let upload = client
        .create_multipart_upload()
        .bucket("absent")
        .key("nothing-here")
        .send()
        .await
        .unwrap();
    let upload_id = upload.upload_id().unwrap();
    let part = client
        .upload_part()
        .bucket("absent")
        .key("nothing-here")
        .upload_id(upload_id)
        .part_number(1)
        .body(ByteStream::from_static(b"only part"))
        .send()
        .await
        .unwrap();
    let parts = CompletedMultipartUpload::builder()
        .parts(
            CompletedPart::builder()
                .part_number(1)
                .e_tag(part.e_tag().unwrap())
                .build(),
        )
        .build();
    let err = client
        .complete_multipart_upload()
        .bucket("absent")
        .key("nothing-here")
        .upload_id(upload_id)
        .if_match("\"deadbeef\"")
        .multipart_upload(parts.clone())
        .send()
        .await
        .expect_err("If-Match on a missing upload destination must fail");
    assert_eq!(failure(&err, http_status), (404, "NoSuchKey".to_string()));

    // The refused completion keeps the upload and its parts.
    client
        .complete_multipart_upload()
        .bucket("absent")
        .key("nothing-here")
        .upload_id(upload_id)
        .multipart_upload(parts)
        .send()
        .await
        .expect("the upload can still be completed");
    let body = client
        .get_object()
        .bucket("absent")
        .key("nothing-here")
        .send()
        .await
        .unwrap()
        .body
        .collect()
        .await
        .unwrap()
        .into_bytes();
    assert_eq!(body.as_ref(), b"only part");
}

#[tokio::test]
async fn if_match_against_a_delete_marker_is_no_such_key() {
    let client = make_s3_client().await;
    client
        .create_bucket()
        .bucket("versioned")
        .send()
        .await
        .unwrap();
    client
        .put_bucket_versioning()
        .bucket("versioned")
        .versioning_configuration(
            VersioningConfiguration::builder()
                .status(BucketVersioningStatus::Enabled)
                .build(),
        )
        .send()
        .await
        .unwrap();
    let put = client
        .put_object()
        .bucket("versioned")
        .key("k")
        .body(ByteStream::from_static(b"v1"))
        .send()
        .await
        .unwrap();
    let etag = put.e_tag().unwrap().to_string();
    client
        .delete_object()
        .bucket("versioned")
        .key("k")
        .send()
        .await
        .unwrap();

    let err = client
        .put_object()
        .bucket("versioned")
        .key("k")
        .if_match(&etag)
        .body(ByteStream::from_static(b"v2"))
        .send()
        .await
        .expect_err("If-Match against a delete marker must fail");
    assert_eq!(failure(&err, http_status), (404, "NoSuchKey".to_string()));

    // `If-None-Match: *` succeeds over a delete marker.
    client
        .put_object()
        .bucket("versioned")
        .key("k")
        .if_none_match("*")
        .body(ByteStream::from_static(b"v3"))
        .send()
        .await
        .expect("If-None-Match: * over a delete marker must succeed");
}
