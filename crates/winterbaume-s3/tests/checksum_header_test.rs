//! Checksums sent as `x-amz-checksum-<alg>` headers of an unframed body
//! ( `aws-chunked` trailers are covered by `aws_chunked_test.rs` ).
//!
//! S3 verifies them: a mismatch is `400 BadDigest`, a value that is not the
//! base64 of a digest of the right size is `400 InvalidRequest`.
//! <https://docs.aws.amazon.com/AmazonS3/latest/userguide/checking-object-integrity.html>

use std::str::FromStr;

use aws_sdk_s3::config::BehaviorVersion;
use aws_sdk_s3::error::{ProvideErrorMetadata, SdkError};
use aws_sdk_s3::primitives::ByteStream;
use aws_smithy_checksums::ChecksumAlgorithm;
use winterbaume_core::MockAws;
use winterbaume_s3::S3Service;

async fn make_s3_client() -> aws_sdk_s3::Client {
    let mock = MockAws::builder().with_service(S3Service::new()).build();
    let config = aws_config::defaults(BehaviorVersion::latest())
        .http_client(mock.http_client())
        .credentials_provider(mock.credentials_provider())
        .region(aws_sdk_s3::config::Region::new("us-east-1"))
        .load()
        .await;
    aws_sdk_s3::Client::new(&config)
}

/// The base64 checksum of `data`, as the header carries it.
fn checksum(algorithm: &str, data: &[u8]) -> String {
    let mut checksum = ChecksumAlgorithm::from_str(algorithm).unwrap().into_impl();
    checksum.update(data);
    checksum.header_value().to_str().unwrap().to_string()
}

fn failure<E: ProvideErrorMetadata>(
    err: &SdkError<E, aws_sdk_s3::config::http::HttpResponse>,
) -> (u16, String, String) {
    let service = err.as_service_error();
    (
        err.raw_response()
            .map(|r| r.status().as_u16())
            .unwrap_or_default(),
        service
            .and_then(|e| e.code())
            .unwrap_or_default()
            .to_string(),
        service
            .and_then(|e| e.message())
            .unwrap_or_default()
            .to_string(),
    )
}

#[tokio::test]
async fn put_object_verifies_a_sha256_header() {
    let client = make_s3_client().await;
    client.create_bucket().bucket("sums").send().await.unwrap();

    client
        .put_object()
        .bucket("sums")
        .key("good")
        .checksum_sha256(checksum("sha256", b"payload"))
        .body(ByteStream::from_static(b"payload"))
        .send()
        .await
        .expect("a matching checksum is accepted");

    let err = client
        .put_object()
        .bucket("sums")
        .key("bad")
        .checksum_sha256(checksum("sha256", b"something else"))
        .body(ByteStream::from_static(b"payload"))
        .send()
        .await
        .expect_err("a mismatching checksum is refused");
    assert_eq!(
        failure(&err),
        (
            400,
            "BadDigest".to_string(),
            "The SHA256 you specified did not match the calculated checksum.".to_string()
        )
    );
    // Nothing was stored.
    let err = client
        .head_object()
        .bucket("sums")
        .key("bad")
        .send()
        .await
        .expect_err("the refused object does not exist");
    assert_eq!(err.raw_response().unwrap().status().as_u16(), 404);
}

#[tokio::test]
async fn put_object_verifies_every_supported_algorithm() {
    let client = make_s3_client().await;
    client.create_bucket().bucket("algs").send().await.unwrap();

    for algorithm in ["crc32", "crc32c", "crc64nvme", "sha1", "sha256"] {
        let wrong = checksum(algorithm, b"not the body");
        let request = client
            .put_object()
            .bucket("algs")
            .key(algorithm)
            .body(ByteStream::from_static(b"the body"));
        let request = match algorithm {
            "crc32" => request.checksum_crc32(wrong),
            "crc32c" => request.checksum_crc32_c(wrong),
            "crc64nvme" => request.checksum_crc64_nvme(wrong),
            "sha1" => request.checksum_sha1(wrong),
            _ => request.checksum_sha256(wrong),
        };
        let err = request.send().await.expect_err(algorithm);
        let (status, code, _) = failure(&err);
        assert_eq!((status, code.as_str()), (400, "BadDigest"), "{algorithm}");
    }
}

#[tokio::test]
async fn a_malformed_checksum_value_is_invalid_request() {
    let client = make_s3_client().await;
    client
        .create_bucket()
        .bucket("malformed")
        .send()
        .await
        .unwrap();

    // Not base64, and base64 of the wrong size ( a CRC32 in the SHA-256 header ).
    for value in ["not base64!", checksum("crc32", b"payload").as_str()] {
        let err = client
            .put_object()
            .bucket("malformed")
            .key("k")
            .checksum_sha256(value)
            .body(ByteStream::from_static(b"payload"))
            .send()
            .await
            .expect_err(value);
        assert_eq!(
            failure(&err),
            (
                400,
                "InvalidRequest".to_string(),
                "Value for x-amz-checksum-sha256 header is invalid.".to_string()
            ),
            "{value}"
        );
    }
}

#[tokio::test]
async fn upload_part_verifies_its_checksum_header() {
    let client = make_s3_client().await;
    client.create_bucket().bucket("parts").send().await.unwrap();
    let upload = client
        .create_multipart_upload()
        .bucket("parts")
        .key("big")
        .send()
        .await
        .unwrap();
    let upload_id = upload.upload_id().unwrap();

    let err = client
        .upload_part()
        .bucket("parts")
        .key("big")
        .upload_id(upload_id)
        .part_number(1)
        .checksum_sha256(checksum("sha256", b"other"))
        .body(ByteStream::from_static(b"part data"))
        .send()
        .await
        .expect_err("a mismatching part checksum is refused");
    assert_eq!(failure(&err).1, "BadDigest");

    client
        .upload_part()
        .bucket("parts")
        .key("big")
        .upload_id(upload_id)
        .part_number(1)
        .checksum_sha256(checksum("sha256", b"part data"))
        .body(ByteStream::from_static(b"part data"))
        .send()
        .await
        .expect("a matching part checksum is accepted");
}
