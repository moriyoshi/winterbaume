//! Anonymous pulls from an OCI registry, through `oci-client`, with retries
//! ( `backon` ): anonymous pulls from `public.ecr.aws` are rate-limited.

use std::path::Path;
use std::time::Duration;

use backon::{ExponentialBuilder, Retryable as _};
use bytes::Bytes;
use oci_client::client::{ClientConfig, ClientProtocol};
use oci_client::errors::{OciDistributionError, OciErrorCode};
use oci_client::manifest::ImageIndexEntry;
use oci_client::secrets::RegistryAuth;
use oci_client::{Client, Reference, RegistryOperation};
use tokio::io::AsyncWriteExt as _;

use super::layout::digest_hex;
use super::{Arch, ImageRef, Layer, OciError, ResolvedManifest};

/// Pulls images from one registry.
pub struct RegistryClient {
    /// `host[:port]`.
    registry: String,
    /// One client per architecture: the platform an index resolves to is
    /// part of a client's configuration.
    amd64: Client,
    arm64: Client,
}

impl std::fmt::Debug for RegistryClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegistryClient")
            .field("registry", &self.registry)
            .finish_non_exhaustive()
    }
}

/// The retry policy: 0.5 s doubling, up to five retries.
fn backoff() -> ExponentialBuilder {
    ExponentialBuilder::default()
        .with_min_delay(Duration::from_millis(500))
        .with_max_delay(Duration::from_secs(8))
        .with_max_times(5)
}

/// Whether a failure may go away when asked again: throttling, server
/// errors, and connections that failed or broke.
fn retryable(error: &OciDistributionError) -> bool {
    match error {
        OciDistributionError::RequestError(_) | OciDistributionError::IoError(_) => true,
        OciDistributionError::ServerError { code, .. } => *code == 429 || *code >= 500,
        OciDistributionError::RegistryError { envelope, .. } => envelope
            .errors
            .iter()
            .any(|e| e.code == OciErrorCode::Toomanyrequests),
        _ => false,
    }
}

fn is_connect_error(error: &OciDistributionError) -> bool {
    matches!(error, OciDistributionError::RequestError(e) if e.is_connect())
}

fn classify(error: OciDistributionError) -> OciError {
    use OciDistributionError as E;
    let not_found = match &error {
        E::ImageManifestNotFoundError(_) => true,
        E::ServerError { code, .. } => *code == 404,
        E::RegistryError { envelope, .. } => envelope.errors.iter().any(|e| {
            matches!(
                e.code,
                OciErrorCode::ManifestUnknown
                    | OciErrorCode::NameUnknown
                    | OciErrorCode::BlobUnknown
                    | OciErrorCode::NotFound
            )
        }),
        _ => false,
    };
    match error {
        _ if not_found => OciError::NotFound(error.to_string()),
        E::DigestError(_)
        | E::ManifestParsingError(_)
        | E::VersionedParsingError(_)
        | E::JsonError(_)
        | E::SpecViolationError(_)
        | E::UnsupportedMediaTypeError(_)
        | E::UnsupportedSchemaVersionError(_) => OciError::Invalid(error.to_string()),
        E::IoError(e) => OciError::Io(e),
        E::RequestError(e) => OciError::Registry(e.without_url().to_string()),
        other => OciError::Registry(other.to_string()),
    }
}

impl RegistryClient {
    /// A client for the registry at `base_url`, such as
    /// `https://public.ecr.aws`; `http://` URLs are spoken to in plain HTTP.
    pub fn new(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into();
        let (plain, registry) = match base_url.strip_prefix("http://") {
            Some(rest) => (true, rest),
            None => (
                false,
                base_url.strip_prefix("https://").unwrap_or(&base_url),
            ),
        };
        let registry = registry.trim_end_matches('/').to_string();
        let client = |arch: Arch| {
            let wanted = arch.oci_name();
            Client::new(ClientConfig {
                protocol: if plain {
                    ClientProtocol::Http
                } else {
                    ClientProtocol::Https
                },
                platform_resolver: Some(Box::new(move |entries: &[ImageIndexEntry]| {
                    entries
                        .iter()
                        .find(|e| {
                            e.platform.as_ref().is_some_and(|p| {
                                p.os.to_string() == "linux" && p.architecture.to_string() == wanted
                            })
                        })
                        .map(|e| e.digest.clone())
                })),
                user_agent: concat!("winterbaume-lambda-vm/", env!("CARGO_PKG_VERSION")),
                ..ClientConfig::default()
            })
        };
        Self {
            amd64: client(Arch::Amd64),
            arm64: client(Arch::Arm64),
            registry,
        }
    }

    fn client(&self, arch: Arch) -> &Client {
        match arch {
            Arch::Amd64 => &self.amd64,
            Arch::Arm64 => &self.arm64,
        }
    }

    fn reference(&self, image: &ImageRef) -> Reference {
        let (registry, repository) = (self.registry.clone(), image.repository.clone());
        match &image.digest {
            Some(digest) => Reference::with_digest(registry, repository, digest.clone()),
            None => Reference::with_tag(registry, repository, image.tag.clone()),
        }
    }

    /// Run `operation` ( which authenticates first ) with retries.  A
    /// refused connection, meaning no registry there, is retried once.
    async fn retrying<T, F, Fut>(&self, operation: F) -> Result<T, OciError>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T, OciDistributionError>>,
    {
        let mut connect_failures = 0;
        operation
            .retry(backoff())
            .sleep(tokio::time::sleep)
            .when(|e| {
                if is_connect_error(e) {
                    connect_failures += 1;
                    return connect_failures < 2;
                }
                retryable(e)
            })
            .notify(
                |e, after| tracing::debug!(error = %e, ?after, "registry request failed; retrying"),
            )
            .await
            .map_err(classify)
    }

    /// The `linux/<arch>` manifest that `image` resolves to.
    pub async fn resolve(
        &self,
        image: &ImageRef,
        arch: Arch,
    ) -> Result<ResolvedManifest, OciError> {
        let reference = self.reference(image);
        let client = self.client(arch);
        let (manifest, digest) = self
            .retrying(|| async {
                client
                    .auth(
                        &reference,
                        &RegistryAuth::Anonymous,
                        RegistryOperation::Pull,
                    )
                    .await?;
                client
                    .pull_image_manifest(&reference, &RegistryAuth::Anonymous)
                    .await
            })
            .await?;
        Ok(ResolvedManifest {
            digest,
            config_digest: manifest.config.digest.clone(),
            layers: manifest
                .layers
                .iter()
                .map(|l| Layer {
                    digest: l.digest.clone(),
                    media_type: l.media_type.clone(),
                    size: u64::try_from(l.size).unwrap_or_default(),
                })
                .collect(),
        })
    }

    /// Fetch a small blob ( an image configuration ), checking its digest.
    pub async fn fetch_blob(&self, image: &ImageRef, digest: &str) -> Result<Bytes, OciError> {
        digest_hex(digest)?;
        let reference = self.reference(image);
        let client = &self.amd64;
        let body = self
            .retrying(|| async {
                client
                    .auth(
                        &reference,
                        &RegistryAuth::Anonymous,
                        RegistryOperation::Pull,
                    )
                    .await?;
                let mut body = Vec::new();
                client.pull_blob(&reference, digest, &mut body).await?;
                Ok(body)
            })
            .await?;
        Ok(Bytes::from(body))
    }

    /// Stream a blob ( a layer ) to `dest`, checking its digest.  The blob
    /// is written next to `dest` first and renamed into place only when it
    /// is complete and correct.  A download cut short is started again.
    pub async fn download_blob(
        &self,
        image: &ImageRef,
        digest: &str,
        dest: &Path,
    ) -> Result<(), OciError> {
        digest_hex(digest)?;
        let reference = self.reference(image);
        let client = &self.amd64;
        let mut part = dest.as_os_str().to_os_string();
        part.push(".part");
        let part = std::path::PathBuf::from(part);
        let result = self
            .retrying(|| async {
                client
                    .auth(
                        &reference,
                        &RegistryAuth::Anonymous,
                        RegistryOperation::Pull,
                    )
                    .await?;
                let mut file = tokio::fs::File::create(&part).await?;
                client.pull_blob(&reference, digest, &mut file).await?;
                file.flush().await?;
                file.sync_all().await?;
                Ok(())
            })
            .await;
        match result {
            Ok(()) => Ok(tokio::fs::rename(&part, dest).await?),
            Err(e) => {
                let _ = tokio::fs::remove_file(&part).await;
                Err(e)
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::oci::ImageConfig;
    use crate::oci::layout::sha256_digest;
    use std::collections::HashMap;

    const OCI_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
    const OCI_INDEX: &str = "application/vnd.oci.image.index.v1+json";
    const OCI_LAYER_GZIP: &str = "application/vnd.oci.image.layer.v1.tar+gzip";
    use http_body_util::Full;
    use hyper::body::Incoming;
    use hyper::{Request, Response, StatusCode};
    use serde_json::json;
    use std::convert::Infallible;
    use std::io::Write;
    use std::sync::Arc;

    /// A registry serving one repository, `lambda/nodejs:22`.
    struct FakeRegistry {
        /// Path to (content type, body).
        routes: HashMap<String, (String, Vec<u8>)>,
        token: String,
        base: String,
        /// Tag lookups still to answer with 429.
        throttle: std::sync::Mutex<u32>,
    }

    fn gzip_layer() -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Regular);
        header.set_mode(0o644);
        header.set_size(2);
        builder
            .append_data(&mut header, "hello", &b"hi"[..])
            .unwrap();
        let tar = builder.into_inner().unwrap();
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&tar).unwrap();
        encoder.finish().unwrap()
    }

    pub(crate) struct Fixture {
        pub(crate) base: String,
        pub(crate) arm_manifest: String,
        config: String,
        layer: String,
        layer_bytes: Vec<u8>,
        tampered: String,
    }

    pub(crate) async fn start() -> Fixture {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());

        let mut routes = HashMap::new();
        let repo = "/v2/lambda/nodejs";
        let mut put = |path: String, content_type: &str, body: Vec<u8>| {
            routes.insert(path, (content_type.to_string(), body));
        };
        let config = json!({"config": {"Env": ["PATH=/usr/bin", "LAMBDA_TASK_ROOT=/var/task"],
                                       "Entrypoint": ["/lambda-entrypoint.sh"], "WorkingDir": "/var/task"}})
        .to_string()
        .into_bytes();
        let config_digest = sha256_digest(&config);
        let layer = gzip_layer();
        let layer_digest = sha256_digest(&layer);
        let tampered_digest = sha256_digest(b"original");
        put(
            format!("{repo}/blobs/{config_digest}"),
            "application/octet-stream",
            config,
        );
        // Layers are redirected, as public.ecr.aws does to its CDN.
        put(
            format!("/cdn/{layer_digest}"),
            "application/octet-stream",
            layer.clone(),
        );
        put(
            format!("{repo}/blobs/{tampered_digest}"),
            "application/octet-stream",
            b"changed".to_vec(),
        );

        let manifest = |arch: &str| {
            json!({
                "schemaVersion": 2,
                "mediaType": OCI_MANIFEST,
                "config": {"mediaType": "application/vnd.oci.image.config.v1+json",
                           "digest": config_digest, "size": 1},
                "layers": [{"mediaType": OCI_LAYER_GZIP, "digest": layer_digest,
                            "size": layer.len(), "annotations": {"arch": arch}}],
            })
            .to_string()
            .into_bytes()
        };
        let amd = manifest("amd64");
        let arm = manifest("arm64");
        let amd_digest = sha256_digest(&amd);
        let arm_digest = sha256_digest(&arm);
        put(format!("{repo}/manifests/{amd_digest}"), OCI_MANIFEST, amd);
        put(format!("{repo}/manifests/{arm_digest}"), OCI_MANIFEST, arm);
        let index = json!({
            "schemaVersion": 2,
            "mediaType": OCI_INDEX,
            "manifests": [
                {"mediaType": OCI_MANIFEST, "digest": amd_digest, "size": 1,
                 "platform": {"os": "linux", "architecture": "amd64"}},
                {"mediaType": OCI_MANIFEST, "digest": amd_digest, "size": 1,
                 "platform": {"os": "unknown", "architecture": "unknown"}},
                {"mediaType": OCI_MANIFEST, "digest": arm_digest, "size": 1,
                 "platform": {"os": "linux", "architecture": "arm64", "variant": "v8"}},
            ],
        })
        .to_string()
        .into_bytes();
        put(format!("{repo}/manifests/22"), OCI_INDEX, index);

        let registry = Arc::new(FakeRegistry {
            routes,
            token: "secret-token".to_string(),
            base: base.clone(),
            throttle: std::sync::Mutex::new(2),
        });
        tokio::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    return;
                };
                let registry = registry.clone();
                tokio::spawn(async move {
                    let service = hyper::service::service_fn(move |req| {
                        let registry = registry.clone();
                        async move { Ok::<_, Infallible>(registry.handle(req)) }
                    });
                    let _ = hyper::server::conn::http1::Builder::new()
                        .serve_connection(hyper_util::rt::TokioIo::new(stream), service)
                        .await;
                });
            }
        });
        Fixture {
            base,
            arm_manifest: arm_digest,
            config: config_digest,
            layer: layer_digest,
            layer_bytes: layer,
            tampered: tampered_digest,
        }
    }

    impl FakeRegistry {
        fn handle(&self, req: Request<Incoming>) -> Response<Full<Bytes>> {
            let path = req.uri().path().to_string();
            let respond = |status: StatusCode, body: Vec<u8>| {
                Response::builder()
                    .status(status)
                    .body(Full::new(Bytes::from(body)))
                    .unwrap()
            };
            if path == "/token" {
                let query = req.uri().query().unwrap_or_default();
                assert!(
                    query.contains("scope=repository%3Alambda%2Fnodejs%3Apull"),
                    "{query}"
                );
                assert!(query.contains("service=fake"), "{query}");
                return respond(
                    StatusCode::OK,
                    json!({"token": self.token}).to_string().into_bytes(),
                );
            }
            if path.starts_with("/v2/") {
                let authorised = req
                    .headers()
                    .get("authorization")
                    .and_then(|v| v.to_str().ok())
                    == Some(&format!("Bearer {}", self.token));
                if !authorised {
                    return Response::builder()
                        .status(StatusCode::UNAUTHORIZED)
                        .header(
                            "www-authenticate",
                            format!(
                                r#"Bearer realm="{}/token",service="fake",scope="aws""#,
                                self.base
                            ),
                        )
                        .body(Full::new(Bytes::new()))
                        .unwrap();
                }
                // The first two tag lookups are throttled, as public.ecr.aws
                // throttles anonymous pulls.
                if path.ends_with("/manifests/22") && {
                    let mut left = self.throttle.lock().unwrap();
                    let throttled = *left > 0;
                    *left = left.saturating_sub(1);
                    throttled
                } {
                    return Response::builder()
                        .status(StatusCode::TOO_MANY_REQUESTS)
                        .header("retry-after", "0")
                        .body(Full::new(Bytes::new()))
                        .unwrap();
                }
                if let Some(digest) = path.strip_prefix("/v2/lambda/nodejs/blobs/")
                    && !self.routes.contains_key(&path)
                    && self.routes.contains_key(&format!("/cdn/{digest}"))
                {
                    return Response::builder()
                        .status(StatusCode::TEMPORARY_REDIRECT)
                        .header("location", format!("{}/cdn/{digest}", self.base))
                        .body(Full::new(Bytes::new()))
                        .unwrap();
                }
            }
            match self.routes.get(&path) {
                Some((content_type, body)) => Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", content_type)
                    .body(Full::new(Bytes::from(body.clone())))
                    .unwrap(),
                None => respond(StatusCode::NOT_FOUND, b"{}".to_vec()),
            }
        }
    }

    fn nodejs(tag: &str) -> ImageRef {
        ImageRef {
            repository: "lambda/nodejs".to_string(),
            tag: tag.to_string(),
            digest: None,
        }
    }

    #[tokio::test]
    async fn pulls_the_requested_platform() {
        let fixture = start().await;
        let client = RegistryClient::new(&fixture.base);
        let resolved = client.resolve(&nodejs("22"), Arch::Arm64).await.unwrap();
        assert_eq!(resolved.digest, fixture.arm_manifest);
        assert_eq!(resolved.config_digest, fixture.config);
        assert_eq!(resolved.layers.len(), 1);
        assert_eq!(resolved.layers[0].digest, fixture.layer);
        assert_eq!(resolved.layers[0].media_type, OCI_LAYER_GZIP);
        let by_digest = ImageRef {
            digest: Some(fixture.arm_manifest.clone()),
            ..nodejs("no-such-tag")
        };
        assert_eq!(
            client.resolve(&by_digest, Arch::Arm64).await.unwrap(),
            resolved
        );

        let config = client
            .fetch_blob(&nodejs("22"), &fixture.config)
            .await
            .unwrap();
        let config = ImageConfig::from_config_blob(&config).unwrap();
        assert_eq!(config.entrypoint, vec!["/lambda-entrypoint.sh".to_string()]);
        assert_eq!(config.working_dir.as_deref(), Some("/var/task"));
        assert!(
            config
                .env_pairs()
                .any(|(k, v)| k == "PATH" && v == "/usr/bin")
        );

        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("layer");
        client
            .download_blob(&nodejs("22"), &fixture.layer, &dest)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), fixture.layer_bytes);

        let root = dir.path().join("rootfs");
        crate::oci::unpack_layers(&root, &[(dest.clone(), OCI_LAYER_GZIP.to_string())])
            .await
            .unwrap();
        assert_eq!(std::fs::read(root.join("hello")).unwrap(), b"hi");
    }

    #[tokio::test]
    async fn digest_mismatches_and_missing_tags_are_reported() {
        let fixture = start().await;
        let client = RegistryClient::new(&fixture.base);
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("blob");
        let err = client
            .download_blob(&nodejs("22"), &fixture.tampered, &dest)
            .await
            .unwrap_err();
        assert!(matches!(err, OciError::Invalid(_)), "{err}");
        assert!(!dest.exists());
        assert!(!dir.path().join("blob.part").exists());
        assert!(matches!(
            client
                .fetch_blob(&nodejs("22"), &fixture.tampered)
                .await
                .unwrap_err(),
            OciError::Invalid(_)
        ));

        let err = client
            .resolve(&nodejs("404"), Arch::Amd64)
            .await
            .unwrap_err();
        assert!(matches!(err, OciError::NotFound(_)), "{err}");
        assert!(!err.to_string().contains("secret-token"));

        assert!(matches!(
            client
                .fetch_blob(&nodejs("22"), "sha256:../../x")
                .await
                .unwrap_err(),
            OciError::Invalid(_)
        ));
    }
}
