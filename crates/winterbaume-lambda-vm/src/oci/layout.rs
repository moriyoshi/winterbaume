//! Reading an OCI image layout directory ( `oci-layout`, `index.json`,
//! `blobs/sha256/<hex>` ), as written by `skopeo copy ... oci:DIR`.

use std::path::{Path, PathBuf};

use oci_spec::image::{Descriptor, DigestAlgorithm, ImageIndex, ImageManifest, MediaType, Os};
use sha2::{Digest as _, Sha256};

use super::{Arch, Layer, OciError, ResolvedManifest};

/// An OCI image layout on disk.
#[derive(Debug, Clone)]
pub struct OciLayout {
    root: PathBuf,
}

/// How deeply nested indexes may be.
const MAX_INDEX_DEPTH: usize = 4;

/// Docker's name for an image index.
const DOCKER_MANIFEST_LIST: &str = "application/vnd.docker.distribution.manifest.list.v2+json";

fn invalid(what: &str) -> impl FnOnce(oci_spec::OciSpecError) -> OciError + '_ {
    move |e| OciError::Invalid(format!("{what}: {e}"))
}

/// `sha256:<hex>` of `bytes`.
pub(crate) fn sha256_digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// The hex part of a well-formed `sha256:` digest, or an error for anything
/// else.
pub(crate) fn digest_hex(digest: &str) -> Result<String, OciError> {
    let parsed: oci_spec::image::Digest = digest.parse().map_err(invalid("digest"))?;
    if *parsed.algorithm() != DigestAlgorithm::Sha256 {
        return Err(OciError::Invalid(format!("unsupported digest: {digest}")));
    }
    Ok(parsed.digest().to_string())
}

/// Whether the descriptor points at an index rather than at a manifest.
fn is_index(descriptor: &Descriptor) -> bool {
    match descriptor.media_type() {
        MediaType::ImageIndex => true,
        MediaType::Other(other) => other == DOCKER_MANIFEST_LIST,
        _ => false,
    }
}

/// The manifest for `linux/<arch>`, ignoring attestation entries ( platform
/// `unknown/unknown` ); a lone entry without a platform is taken as is.
fn select(manifests: &[Descriptor], arch: Arch) -> Option<&Descriptor> {
    manifests
        .iter()
        .find(|d| {
            d.platform().as_ref().is_some_and(|p| {
                *p.os() == Os::Linux && p.architecture().to_string() == arch.oci_name()
            })
        })
        .or(match manifests {
            [only] if only.platform().is_none() => Some(only),
            _ => None,
        })
}

impl ResolvedManifest {
    pub(crate) fn from_manifest(manifest: &ImageManifest, digest: String) -> Self {
        Self {
            digest,
            config_digest: manifest.config().digest().to_string(),
            layers: manifest
                .layers()
                .iter()
                .map(|l| Layer {
                    digest: l.digest().to_string(),
                    media_type: l.media_type().to_string(),
                    size: l.size(),
                })
                .collect(),
        }
    }
}

impl OciLayout {
    /// Open the layout at `dir`.
    pub fn open(dir: &Path) -> Result<Self, OciError> {
        if !dir.join("index.json").is_file() {
            return Err(OciError::NotFound(format!(
                "{} is not an OCI image layout ( no index.json )",
                dir.display()
            )));
        }
        Ok(Self {
            root: dir.to_path_buf(),
        })
    }

    /// The `linux/<arch>` image of the layout.
    pub fn resolve(&self, arch: Arch) -> Result<ResolvedManifest, OciError> {
        let mut index =
            ImageIndex::from_file(self.root.join("index.json")).map_err(invalid("index.json"))?;
        for _ in 0..MAX_INDEX_DEPTH {
            let chosen = select(index.manifests(), arch).ok_or_else(|| {
                OciError::NotFound(format!(
                    "no linux/{} image in {}",
                    arch.oci_name(),
                    self.root.display()
                ))
            })?;
            let digest = chosen.digest().to_string();
            let bytes = self.read_blob(&digest)?;
            if is_index(chosen) {
                index = ImageIndex::from_reader(&bytes[..]).map_err(invalid("image index"))?;
                continue;
            }
            let manifest =
                ImageManifest::from_reader(&bytes[..]).map_err(invalid("image manifest"))?;
            return Ok(ResolvedManifest::from_manifest(&manifest, digest));
        }
        Err(OciError::Invalid(
            "image indexes nested too deeply".to_string(),
        ))
    }

    /// Where the blob with `digest` is stored.
    pub fn blob_path(&self, digest: &str) -> Result<PathBuf, OciError> {
        let hex = digest_hex(digest)?;
        Ok(self.root.join("blobs").join("sha256").join(hex))
    }

    /// Read a blob, checking its digest.
    pub fn read_blob(&self, digest: &str) -> Result<Vec<u8>, OciError> {
        let path = self.blob_path(digest)?;
        let bytes = std::fs::read(&path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => OciError::NotFound(format!("blob {digest}")),
            _ => OciError::Io(e),
        })?;
        let actual = sha256_digest(&bytes);
        if actual != digest {
            return Err(OciError::Invalid(format!(
                "blob {digest} has digest {actual}"
            )));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const OCI_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
    const OCI_INDEX: &str = "application/vnd.oci.image.index.v1+json";
    const OCI_LAYER_GZIP: &str = "application/vnd.oci.image.layer.v1.tar+gzip";

    fn put(root: &Path, bytes: &[u8]) -> String {
        let digest = sha256_digest(bytes);
        let dir = root.join("blobs/sha256");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(digest_hex(&digest).unwrap()), bytes).unwrap();
        digest
    }

    fn manifest(root: &Path, label: &str) -> (String, usize, String) {
        let config = put(
            root,
            json!({"config": {"Env": [format!("ARCH={label}")]}})
                .to_string()
                .as_bytes(),
        );
        let layer = put(root, label.as_bytes());
        let body = json!({
            "schemaVersion": 2,
            "mediaType": OCI_MANIFEST,
            "config": {"mediaType": "application/vnd.oci.image.config.v1+json", "digest": config, "size": 1},
            "layers": [{"mediaType": OCI_LAYER_GZIP, "digest": layer, "size": label.len()}],
        })
        .to_string();
        (put(root, body.as_bytes()), body.len(), config)
    }

    #[test]
    fn resolves_the_requested_architecture_through_nested_indexes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (amd, amd_len, _) = manifest(root, "amd64");
        let (arm, arm_len, arm_config) = manifest(root, "arm64");
        let inner = json!({
            "schemaVersion": 2,
            "mediaType": OCI_INDEX,
            "manifests": [
                {"mediaType": OCI_MANIFEST, "digest": amd, "size": amd_len,
                 "platform": {"os": "linux", "architecture": "amd64"}},
                {"mediaType": OCI_MANIFEST, "digest": arm, "size": arm_len,
                 "platform": {"os": "linux", "architecture": "arm64", "variant": "v8"}},
                {"mediaType": OCI_MANIFEST, "digest": amd, "size": amd_len,
                 "platform": {"os": "unknown", "architecture": "unknown"}},
            ],
        })
        .to_string();
        let inner_digest = put(root, inner.as_bytes());
        std::fs::write(
            root.join("index.json"),
            json!({"schemaVersion": 2, "manifests": [
                {"mediaType": OCI_INDEX, "digest": inner_digest, "size": inner.len()}
            ]})
            .to_string(),
        )
        .unwrap();
        std::fs::write(root.join("oci-layout"), r#"{"imageLayoutVersion":"1.0.0"}"#).unwrap();

        let layout = OciLayout::open(root).unwrap();
        let resolved = layout.resolve(Arch::Arm64).unwrap();
        assert_eq!(resolved.digest, arm);
        assert_eq!(resolved.config_digest, arm_config);
        assert_eq!(resolved.layers.len(), 1);
        let config =
            super::super::ImageConfig::from_config_blob(&layout.read_blob(&arm_config).unwrap())
                .unwrap();
        assert_eq!(config.env, vec!["ARCH=arm64".to_string()]);
        assert_eq!(layout.resolve(Arch::Amd64).unwrap().digest, amd);
    }

    #[test]
    fn a_lone_manifest_without_platform_is_accepted() {
        let dir = tempfile::tempdir().unwrap();
        let (digest, len, _) = manifest(dir.path(), "only");
        std::fs::write(
            dir.path().join("index.json"),
            json!({"schemaVersion": 2, "manifests": [
                {"mediaType": OCI_MANIFEST, "digest": digest, "size": len}
            ]})
            .to_string(),
        )
        .unwrap();
        let layout = OciLayout::open(dir.path()).unwrap();
        assert_eq!(layout.resolve(Arch::Amd64).unwrap().digest, digest);
    }

    #[test]
    fn digests_are_validated() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.json"), "{}").unwrap();
        let layout = OciLayout::open(dir.path()).unwrap();
        for bad in [
            "sha256:../../etc/passwd",
            "sha512:00",
            "sha256:ABCDEF",
            &format!("sha256:{}", "A".repeat(64)),
        ] {
            assert!(layout.blob_path(bad).is_err(), "{bad}");
        }
        let digest = put(dir.path(), b"content");
        std::fs::write(
            dir.path()
                .join("blobs/sha256")
                .join(digest_hex(&digest).unwrap()),
            b"tampered",
        )
        .unwrap();
        assert!(matches!(
            layout.read_blob(&digest).unwrap_err(),
            OciError::Invalid(_)
        ));
        assert!(OciLayout::open(&dir.path().join("missing")).is_err());
    }
}
