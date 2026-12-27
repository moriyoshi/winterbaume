//! The on-disk cache of base images, of functions' own container images and
//! of the deployment packages that run on base images.
//!
//! ```text
//! <cache>/<CACHE_FORMAT>/
//!   images/<manifest hex>/rootfs/          one unpacked image
//!   images/<manifest hex>/image-config.json
//!   images/<manifest hex>/.complete        written last
//!   refs/<repository>/<tag>/<arch>         manifest digest a tag resolved to
//!   function-refs/<hash>/<arch>            the same, for functions' images
//!   tmp/                                   pulls in progress
//!   vm-root/                               the VMs' root: mount points only
//!   run/<uuid>/code/<sha256 hex>/          this process's unpacked packages
//! ```
//!
//! A pull is built under `tmp/` and renamed into place, so concurrent
//! processes sharing the cache never see a partial image.  The whole
//! directory is shared read-only with the VMs ( [`ImageCache::shares`] ),
//! whose agent runs each environment on an overlay of its image, with the
//! package ( of a function that has one ) at `/var/task`.  A process removes its packages when its
//! cache is dropped.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use tokio::sync::OnceCell;
use winterbaume_lambda::{CodeSource, StubReason};

use crate::oci::{
    Arch, ImageConfig, ImageRef, OciError, OciLayout, RegistryClient, ResolvedManifest,
};
use crate::runtimes::RuntimeImage;

/// Version of the cache layout and of how images are unpacked into it.  A
/// cache written by a build with another version is not used: images
/// unpacked before modification times were kept break the JVM, for one.
pub const CACHE_FORMAT: &str = "v2";

/// How long a tag's resolution is trusted before the registry is asked again.
const REF_TTL: Duration = Duration::from_secs(24 * 60 * 60);
/// `run/` directories of processes that went away without cleaning up are
/// removed after this long.
const STALE_RUN_DIR: Duration = Duration::from_secs(24 * 60 * 60);

/// An unpacked image: a base image or a function's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseImage {
    /// Identifies the image's content, for root names.
    pub key: String,
    pub rootfs: PathBuf,
    pub config: ImageConfig,
    pub arch: Arch,
}

/// What a container-image function's image is remembered by: `ImageUri`,
/// code revision and architecture.
type FunctionImageKey = (String, String, Arch);
type FunctionImageCell = Arc<OnceCell<Arc<BaseImage>>>;

/// Whose image is looked for: this decides the registry, and how long the
/// image behind a tag stays the same.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Purpose {
    /// A base image, whose tag is trusted for [`REF_TTL`].
    Base,
    /// A function's image, whose tag is resolved once per code revision.
    Function,
}

type CodeCell = Arc<OnceCell<Result<PathBuf, StubReason>>>;

/// virtio-fs tag of the cache directory.
pub const CACHE_SHARE: &str = "cache";
/// virtio-fs tag of the image directory override.
pub const IMAGES_SHARE: &str = "images";
/// Directories of the VM root: what the guest's init and agent mount on.
const VM_ROOT_DIRS: &[&str] = &["dev", "proc", "sys", "run", "tmp", "mnt"];

pub struct ImageCache {
    root: PathBuf,
    run_dir: PathBuf,
    registry: Option<RegistryClient>,
    function_registry: Option<RegistryClient>,
    image_dir: Option<PathBuf>,
    /// One pull at a time per image reference.
    pulls: Mutex<HashMap<(ImageRef, Arch), Arc<tokio::sync::Mutex<()>>>>,
    /// Images already resolved by this process, and when.
    resolved: Mutex<HashMap<(String, ImageRef, Arch), (Instant, Arc<BaseImage>)>>,
    functions: Mutex<HashMap<FunctionImageKey, FunctionImageCell>>,
    code: Mutex<HashMap<String, CodeCell>>,
}

impl Drop for ImageCache {
    fn drop(&mut self) {
        let _ = remove_tree(&self.run_dir);
    }
}

impl ImageCache {
    /// Open ( and create ) the cache at `root`.  `registry` is the base URL
    /// to pull from, `None` when offline.
    pub fn open(
        root: &Path,
        registry: Option<&str>,
        image_dir: Option<&Path>,
    ) -> Result<Self, StubReason> {
        let root = &root.join(CACHE_FORMAT);
        let unusable = |what: &str, e: std::io::Error| {
            tracing::warn!(cache = %root.display(), error = %e, "{what}");
            StubReason::ImageCacheUnusable
        };
        for dir in ["images", "refs", "function-refs", "tmp", "run"]
            .into_iter()
            .map(String::from)
            .chain(VM_ROOT_DIRS.iter().map(|d| format!("vm-root/{d}")))
        {
            std::fs::create_dir_all(root.join(dir))
                .map_err(|e| unusable("cannot create the Lambda image cache", e))?;
        }
        if !is_case_sensitive(root)
            .map_err(|e| unusable("cannot probe the Lambda image cache", e))?
        {
            tracing::warn!(
                cache = %root.display(),
                "the Lambda image cache is on a case-insensitive file system; \
                 use a case-sensitive volume ( on macOS: a case-sensitive APFS volume )"
            );
            return Err(StubReason::ImageCacheUnusable);
        }
        prune_stale_run_dirs(&root.join("run"));
        let run_dir = root
            .join("run")
            .join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir_all(&run_dir)
            .map_err(|e| unusable("cannot create the Lambda root directory", e))?;
        Ok(Self {
            root: root.to_path_buf(),
            run_dir,
            registry: registry.map(RegistryClient::new),
            function_registry: None,
            image_dir: image_dir.map(Path::to_path_buf),
            pulls: Mutex::new(HashMap::new()),
            resolved: Mutex::new(HashMap::new()),
            functions: Mutex::new(HashMap::new()),
            code: Mutex::new(HashMap::new()),
        })
    }

    /// Pull container-image functions' images from the registry at base URL
    /// `registry`.
    pub fn with_function_registry(mut self, registry: Option<&str>) -> Self {
        self.function_registry = registry.map(RegistryClient::new);
        self
    }

    /// The directory holding this process's unpacked packages.
    pub fn run_dir(&self) -> &Path {
        &self.run_dir
    }

    /// The VMs' root file system: only mount points.
    pub fn vm_root(&self) -> PathBuf {
        self.root.join("vm-root")
    }

    /// The host directories VMs share: the cache, and the image directory
    /// override when there is one.
    pub fn shares(&self) -> Vec<crate::proto::Share> {
        let mut shares = vec![crate::proto::Share {
            tag: CACHE_SHARE.to_string(),
            host_path: self.root.clone(),
        }];
        if let Some(dir) = &self.image_dir {
            shares.push(crate::proto::Share {
                tag: IMAGES_SHARE.to_string(),
                host_path: dir.clone(),
            });
        }
        shares
    }

    /// Where the guest sees the host path `path`, which must be inside one
    /// of the [`shares`](Self::shares).
    pub fn guest_path(&self, path: &Path) -> Option<String> {
        self.shares().into_iter().find_map(|share| {
            let relative = path.strip_prefix(&share.host_path).ok()?;
            let mut guest = PathBuf::from(crate::guest::share_mount_point(&share.tag));
            guest.push(relative);
            guest.to_str().map(str::to_string)
        })
    }

    /// The base image for `runtime`, from the override directory, the cache
    /// or the registry, in that order.
    pub async fn base_image(
        &self,
        runtime: &str,
        image: &RuntimeImage,
        arch: Arch,
    ) -> Result<Arc<BaseImage>, StubReason> {
        let reference = ImageRef {
            repository: image.repository.clone(),
            tag: image.tag.clone(),
            digest: None,
        };
        let memo_key = (runtime.to_string(), reference.clone(), arch);
        if let Some((at, base)) = self.lock_resolved().get(&memo_key)
            && at.elapsed() < REF_TTL
        {
            return Ok(base.clone());
        }
        let lock = self
            .pulls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry((reference.clone(), arch))
            .or_default()
            .clone();
        let _guard = lock.lock().await;

        let in_image_dir = Path::new(crate::runtimes::image_dir_name(runtime));
        let base = match self.lookup_image_dir(in_image_dir, arch).await? {
            Some(base) => base,
            None => {
                self.lookup_cache_or_registry(&reference, arch, Purpose::Base)
                    .await?
            }
        };
        let base = Arc::new(base);
        self.lock_resolved()
            .insert(memo_key, (Instant::now(), base.clone()));
        Ok(base)
    }

    /// The image of a container-image function, from the override directory
    /// or the function registry; the host in `uri` is never contacted.
    ///
    /// As in Lambda, a tag is resolved once per `revision` of the function's
    /// code, though on its first use rather than when it was deployed.  A
    /// failure is not remembered.
    pub async fn function_image(
        &self,
        uri: &str,
        revision: &str,
        arch: Arch,
    ) -> Result<Arc<BaseImage>, StubReason> {
        let cell = self
            .functions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry((uri.to_string(), revision.to_string(), arch))
            .or_default()
            .clone();
        cell.get_or_try_init(|| async {
            let reference = ImageRef::from_image_uri(uri).map_err(|e| {
                tracing::warn!(error = %e, "cannot use a Lambda function's image");
                StubReason::ImageUnavailable
            })?;
            let in_image_dir = Path::new("functions")
                .join(&reference.repository)
                .join(reference.version_dir_name());
            let image = match self.lookup_image_dir(&in_image_dir, arch).await? {
                Some(image) => image,
                None => {
                    self.lookup_cache_or_registry(&reference, arch, Purpose::Function)
                        .await?
                }
            };
            if let Some(built_for) = &image.config.architecture
                && built_for != arch.oci_name()
            {
                tracing::warn!(
                    image = %reference,
                    built_for = %built_for,
                    wanted = arch.oci_name(),
                    "a Lambda function's image is for another architecture"
                );
                return Err(StubReason::ArchitectureUnsupported);
            }
            Ok(Arc::new(image))
        })
        .await
        .cloned()
    }

    fn lock_resolved(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<(String, ImageRef, Arch), (Instant, Arc<BaseImage>)>>
    {
        self.resolved.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `<image_dir>/<name>/<arch>/`: an unpacked `rootfs/`, or an OCI image
    /// layout.
    async fn lookup_image_dir(
        &self,
        name: &Path,
        arch: Arch,
    ) -> Result<Option<BaseImage>, StubReason> {
        let Some(image_dir) = &self.image_dir else {
            return Ok(None);
        };
        let dir = image_dir.join(name).join(arch.lambda_name());
        let rootfs = dir.join("rootfs");
        if rootfs.is_dir() {
            let config = match std::fs::read(dir.join("config.json")) {
                Ok(blob) => ImageConfig::from_config_blob(&blob).map_err(|e| {
                    tracing::warn!(dir = %dir.display(), error = %e, "invalid image configuration");
                    StubReason::ImageUnavailable
                })?,
                Err(_) => default_config(),
            };
            use sha2::Digest as _;
            let key = format!(
                "dir-{:x}",
                sha2::Sha256::digest(rootfs.to_string_lossy().as_bytes())
            )[..20]
                .to_string();
            return Ok(Some(BaseImage {
                key,
                rootfs,
                config,
                arch,
            }));
        }
        if dir.join("index.json").is_file() {
            let layout = OciLayout::open(&dir).map_err(|e| {
                tracing::warn!(dir = %dir.display(), error = %e, "invalid OCI image layout");
                StubReason::ImageUnavailable
            })?;
            let manifest = layout.resolve(arch).map_err(|e| {
                tracing::warn!(dir = %dir.display(), error = %e, "no usable image in the OCI layout");
                StubReason::ImageUnavailable
            })?;
            if let Some(base) = self.cached(&manifest.digest, arch) {
                return Ok(Some(base));
            }
            let config = layout
                .read_blob(&manifest.config_digest)
                .and_then(|blob| ImageConfig::from_config_blob(&blob))
                .map_err(|e| {
                    tracing::warn!(dir = %dir.display(), error = %e, "invalid image configuration");
                    StubReason::ImageUnavailable
                })?;
            let layers = manifest
                .layers
                .iter()
                .map(|l| Ok((layout.blob_path(&l.digest)?, l.media_type.clone())))
                .collect::<Result<Vec<_>, OciError>>()
                .map_err(|e| {
                    tracing::warn!(error = %e, "invalid OCI image layout");
                    StubReason::ImageUnavailable
                })?;
            let base = self.install(&manifest, config, arch, layers, false).await?;
            return Ok(Some(base));
        }
        Ok(None)
    }

    async fn lookup_cache_or_registry(
        &self,
        reference: &ImageRef,
        arch: Arch,
        purpose: Purpose,
    ) -> Result<BaseImage, StubReason> {
        let (refs, registry) = match purpose {
            Purpose::Base => (
                self.root
                    .join("refs")
                    .join(reference.repository.replace('/', "_"))
                    .join(&reference.tag),
                &self.registry,
            ),
            // Any repository name must do here, so its hash is used.
            Purpose::Function => {
                use sha2::Digest as _;
                let hash = sha2::Sha256::digest(reference.to_string());
                (
                    self.root.join("function-refs").join(format!("{hash:x}")),
                    &self.function_registry,
                )
            }
        };
        let ref_file = refs.join(arch.lambda_name());
        let known = std::fs::read_to_string(&ref_file)
            .ok()
            .map(|s| s.trim().to_string())
            .and_then(|digest| self.cached(&digest, arch).map(|base| (digest, base)));
        let fresh = std::fs::metadata(&ref_file)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .is_some_and(|age| age < REF_TTL)
            && purpose == Purpose::Base;
        if let Some((_, base)) = &known
            && (fresh || registry.is_none() || reference.digest.is_some())
        {
            return Ok(base.clone());
        }
        let Some(registry) = registry else {
            tracing::warn!(
                image = %reference,
                arch = arch.lambda_name(),
                "a Lambda image is not in the image directory or the cache, and there is no \
                 registry to pull it from"
            );
            return Err(StubReason::ImageUnavailable);
        };
        match self.pull(registry, reference, arch).await {
            Ok(base) => {
                if let Some(parent) = ref_file.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let digest = base.key.clone();
                let _ = std::fs::write(&ref_file, format!("sha256:{digest}\n"));
                Ok(base)
            }
            Err(e) => {
                // Not for functions: the caller keeps what it is given for
                // the whole code revision, so an old image would hide the
                // one that was just deployed.  An error is asked for again.
                if let Some((_, base)) = known.filter(|_| purpose == Purpose::Base) {
                    tracing::warn!(image = %reference, error = %e, "cannot refresh a Lambda image; using the cached one");
                    // Do not ask again on every invocation.
                    let _ = touch(&ref_file);
                    return Ok(base);
                }
                tracing::warn!(
                    image = %reference,
                    arch = arch.lambda_name(),
                    error = %e,
                    "cannot pull the Lambda image"
                );
                Err(StubReason::ImageUnavailable)
            }
        }
    }

    async fn pull(
        &self,
        registry: &RegistryClient,
        reference: &ImageRef,
        arch: Arch,
    ) -> Result<BaseImage, OciError> {
        let manifest = registry.resolve(reference, arch).await?;
        if let Some(base) = self.cached(&manifest.digest, arch) {
            return Ok(base);
        }
        tracing::info!(
            image = %reference,
            arch = arch.lambda_name(),
            digest = %manifest.digest,
            "pulling Lambda image"
        );
        let config_blob = registry
            .fetch_blob(reference, &manifest.config_digest)
            .await?;
        let config = ImageConfig::from_config_blob(&config_blob)?;
        let downloads = self
            .root
            .join("tmp")
            .join(format!("layers-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&downloads)?;
        let _cleanup = RemoveOnDrop(downloads.clone());
        let mut layers = Vec::new();
        for (index, layer) in manifest.layers.iter().enumerate() {
            let path = downloads.join(format!("{index}"));
            registry
                .download_blob(reference, &layer.digest, &path)
                .await?;
            layers.push((path, layer.media_type.clone()));
        }
        self.install(&manifest, config, arch, layers, true)
            .await
            .map_err(|_| OciError::Invalid("cannot unpack the image".to_string()))
    }

    /// The complete cached image with manifest `digest`, if there is one.
    fn cached(&self, digest: &str, arch: Arch) -> Option<BaseImage> {
        let hex = digest.strip_prefix("sha256:").unwrap_or(digest);
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let dir = self.root.join("images").join(hex);
        if !dir.join(".complete").is_file() {
            return None;
        }
        let config = std::fs::read(dir.join("image-config.json"))
            .ok()
            .and_then(|raw| serde_json::from_slice(&raw).ok())
            .unwrap_or_else(default_config);
        Some(BaseImage {
            key: hex.to_string(),
            rootfs: dir.join("rootfs"),
            config,
            arch,
        })
    }

    /// Unpack `layers` into a new cached image and move it into place.
    async fn install(
        &self,
        manifest: &ResolvedManifest,
        config: ImageConfig,
        arch: Arch,
        layers: Vec<(PathBuf, String)>,
        remove_layers: bool,
    ) -> Result<BaseImage, StubReason> {
        let hex = manifest
            .digest
            .strip_prefix("sha256:")
            .unwrap_or(&manifest.digest)
            .to_string();
        let staging = self
            .root
            .join("tmp")
            .join(format!("image-{}", uuid::Uuid::new_v4().simple()));
        let cleanup = RemoveOnDrop(staging.clone());
        let result = async {
            crate::oci::unpack_layers(&staging.join("rootfs"), &layers).await?;
            if remove_layers {
                for (layer, _) in &layers {
                    let _ = std::fs::remove_file(layer);
                }
            }
            std::fs::write(
                staging.join("image-config.json"),
                serde_json::to_vec(&config).map_err(|e| OciError::Invalid(e.to_string()))?,
            )?;
            std::fs::write(staging.join(".complete"), b"")?;
            let dest = self.root.join("images").join(&hex);
            match std::fs::rename(&staging, &dest) {
                Ok(()) => {
                    std::mem::forget(cleanup);
                    Ok(())
                }
                // Another process finished the same image first.
                Err(_) if dest.join(".complete").is_file() => Ok(()),
                Err(e) => Err(OciError::from(e)),
            }
        }
        .await;
        if let Err(e) = result {
            tracing::warn!(digest = %manifest.digest, error = %e, "cannot unpack the Lambda image");
            return Err(StubReason::ImageUnavailable);
        }
        self.cached(&manifest.digest, arch)
            .map(|mut base| {
                base.config = config;
                base
            })
            .ok_or(StubReason::ImageUnavailable)
    }

    /// The deployment package `code`, unpacked once.
    pub async fn code_dir(&self, code: &CodeSource) -> Result<PathBuf, StubReason> {
        let name = code.sha256_hex();
        let cell = self
            .code
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(name.clone())
            .or_default()
            .clone();
        cell.get_or_init(|| async {
            let package = code.load().await.map_err(|e| {
                tracing::warn!(error = %e, "cannot read the Lambda deployment package");
                StubReason::NoCode
            })?;
            let dest = self.run_dir.join("code").join(&name);
            tokio::task::spawn_blocking(move || unpack_code(&package, &dest).map(|()| dest))
                .await
                .map_err(|_| StubReason::InvalidPackage)?
        })
        .await
        .clone()
    }
}

/// A conservative image configuration for an image directory without one.
fn default_config() -> ImageConfig {
    ImageConfig {
        env: vec![
            "PATH=/var/lang/bin:/usr/local/bin:/usr/bin/:/bin:/opt/bin".to_string(),
            "LD_LIBRARY_PATH=/var/lang/lib:/lib64:/usr/lib64:/var/runtime:/var/runtime/lib:/var/task:/var/task/lib:/opt/lib".to_string(),
            "LANG=en_US.UTF-8".to_string(),
            "LAMBDA_TASK_ROOT=/var/task".to_string(),
            "LAMBDA_RUNTIME_DIR=/var/runtime".to_string(),
        ],
        working_dir: Some("/var/task".to_string()),
        entrypoint: vec!["/lambda-entrypoint.sh".to_string()],
        cmd: Vec::new(),
        architecture: None,
    }
}

/// Unpack `package` at `dest`, through a staging directory.
fn unpack_code(package: &[u8], dest: &Path) -> Result<(), StubReason> {
    let staging = dest.with_extension(format!("tmp-{}", uuid::Uuid::new_v4().simple()));
    let cleanup = RemoveOnDrop(staging.clone());
    winterbaume_lambda::execution::unpack_zip(package, &staging).map_err(|e| {
        tracing::debug!(error = %e, "Lambda deployment package cannot be unpacked");
        StubReason::InvalidPackage
    })?;
    match std::fs::rename(&staging, dest) {
        Ok(()) => {
            std::mem::forget(cleanup);
            Ok(())
        }
        Err(_) if dest.is_dir() => Ok(()),
        Err(e) => {
            tracing::warn!(dir = %dest.display(), error = %e, "cannot unpack the Lambda deployment package");
            Err(StubReason::ImageCacheUnusable)
        }
    }
}

fn is_case_sensitive(dir: &Path) -> std::io::Result<bool> {
    let probe = dir.join(format!(".case-probe-{}-A", std::process::id()));
    std::fs::write(&probe, b"")?;
    let other = dir.join(format!(".case-probe-{}-a", std::process::id()));
    let sensitive = !other.exists();
    let _ = std::fs::remove_file(&probe);
    Ok(sensitive)
}

fn prune_stale_run_dirs(run: &Path) {
    let Ok(entries) = std::fs::read_dir(run) else {
        return;
    };
    for entry in entries.flatten() {
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .is_some_and(|age| age > STALE_RUN_DIR);
        if stale {
            let _ = remove_tree(&entry.path());
        }
    }
}

fn touch(path: &Path) -> std::io::Result<()> {
    std::fs::File::options()
        .write(true)
        .open(path)?
        .set_modified(SystemTime::now())
}

/// Remove a tree, making its directories writable first ( images contain
/// read-only directories ).  Files are never chmod-ed: they may be hard
/// links shared with the cached image.
pub(crate) fn remove_tree(path: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(path).is_err() {
        return Ok(());
    }
    make_dirs_writable(path);
    std::fs::remove_dir_all(path)
}

fn make_dirs_writable(path: &Path) {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return;
    };
    if !meta.is_dir() {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if mode & 0o700 != 0o700 {
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode | 0o700));
        }
    }
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                make_dirs_writable(&entry.path());
            }
        }
    }
}

struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = remove_tree(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, content) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    /// An image directory with an unpacked rootfs for nodejs22.x / arm64.
    fn image_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let rootfs = dir.path().join("nodejs22.x/arm64/rootfs");
        std::fs::create_dir_all(rootfs.join("var/runtime")).unwrap();
        std::fs::create_dir_all(rootfs.join("var/task")).unwrap();
        std::fs::create_dir_all(rootfs.join("tmp")).unwrap();
        std::fs::create_dir_all(rootfs.join("usr/lib64")).unwrap();
        std::fs::write(rootfs.join("var/runtime/bootstrap"), "#!/bin/sh\n").unwrap();
        std::fs::write(rootfs.join("var/task/leftover"), "x").unwrap();
        std::os::unix::fs::symlink("usr/lib64", rootfs.join("lib64")).unwrap();
        std::fs::create_dir_all(rootfs.join("root")).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(rootfs.join("root"), std::fs::Permissions::from_mode(0o550))
            .unwrap();
        std::fs::write(
            dir.path().join("nodejs22.x/arm64/config.json"),
            r#"{"config":{"Env":["PATH=/custom/bin","LANG=C"],"WorkingDir":"/var/task"}}"#,
        )
        .unwrap();
        dir
    }

    fn node22() -> RuntimeImage {
        crate::runtimes::image_for("nodejs22.x").unwrap()
    }

    #[tokio::test]
    async fn image_dir_rootfs_is_used_and_packages_are_unpacked_beside_it() {
        let images = image_dir();
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = ImageCache::open(cache_dir.path(), None, Some(images.path())).unwrap();

        let base = cache
            .base_image("nodejs22.x", &node22(), Arch::Arm64)
            .await
            .unwrap();
        assert_eq!(base.config.env, vec!["PATH=/custom/bin", "LANG=C"]);
        assert!(base.key.starts_with("dir-"));
        assert_eq!(
            cache.guest_path(&base.rootfs).as_deref(),
            Some("/mnt/images/nodejs22.x/arm64/rootfs"),
            "the image directory is shared with the VMs"
        );

        let code = CodeSource::from_bytes(
            "q83vEjRWeJA=",
            zip_of(&[("index.mjs", "export const handler = 1;")]).into(),
        )
        .await;
        let dir = cache.code_dir(&code).await.unwrap();
        assert!(dir.starts_with(cache.run_dir()));
        assert_eq!(
            std::fs::read_to_string(dir.join("index.mjs")).unwrap(),
            "export const handler = 1;"
        );
        let guest = cache.guest_path(&dir).unwrap();
        assert!(guest.starts_with("/mnt/cache/run/"), "{guest}");
        assert!(
            guest.ends_with(&format!("/code/{}", code.sha256_hex())),
            "{guest}"
        );

        // Unpacked once.
        assert_eq!(cache.code_dir(&code).await.unwrap(), dir);

        // The VM root has its mount points; the shares are the cache and the
        // image directory.
        for sub in ["dev", "proc", "sys", "run", "tmp", "mnt"] {
            assert!(cache.vm_root().join(sub).is_dir(), "{sub}");
        }
        let tags: Vec<String> = cache.shares().into_iter().map(|s| s.tag).collect();
        assert_eq!(tags, ["cache", "images"]);
        assert_eq!(cache.guest_path(Path::new("/elsewhere")), None);

        // Removed with the cache; the image stays.
        let run_dir = cache.run_dir().to_path_buf();
        drop(cache);
        assert!(!run_dir.exists());
        assert!(
            images
                .path()
                .join("nodejs22.x/arm64/rootfs/var/runtime/bootstrap")
                .is_file()
        );
    }

    #[tokio::test]
    async fn a_bad_package_is_invalid_and_stays_so() {
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = ImageCache::open(cache_dir.path(), None, None).unwrap();
        let code =
            CodeSource::from_bytes("bm90emlw", bytes::Bytes::from_static(b"not a zip")).await;
        assert_eq!(cache.code_dir(&code).await, Err(StubReason::InvalidPackage));
        assert_eq!(cache.code_dir(&code).await, Err(StubReason::InvalidPackage));
        let leftovers: Vec<_> = std::fs::read_dir(cache.run_dir().join("code"))
            .map(|entries| entries.collect())
            .unwrap_or_default();
        assert!(
            leftovers.is_empty(),
            "a failed unpack leaves nothing behind"
        );
    }

    #[tokio::test]
    async fn offline_without_an_image_is_unavailable() {
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = ImageCache::open(cache_dir.path(), None, None).unwrap();
        assert_eq!(
            cache.base_image("nodejs22.x", &node22(), Arch::Amd64).await,
            Err(StubReason::ImageUnavailable)
        );
        // An unreachable registry, too.
        let cache = ImageCache::open(cache_dir.path(), Some("http://127.0.0.1:9"), None).unwrap();
        assert_eq!(
            cache.base_image("nodejs22.x", &node22(), Arch::Amd64).await,
            Err(StubReason::ImageUnavailable)
        );
    }

    #[tokio::test]
    async fn a_functions_tag_is_resolved_once_per_code_revision() {
        let images = tempfile::tempdir().unwrap();
        let dir = images.path().join("functions/team/app/v1/arm64");
        std::fs::create_dir_all(dir.join("rootfs")).unwrap();
        let deploy = |command: &str, architecture: &str| {
            let config = serde_json::json!({
                "architecture": architecture, "config": {"Cmd": [command]}});
            std::fs::write(dir.join("config.json"), config.to_string()).unwrap();
        };
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = ImageCache::open(cache_dir.path(), None, Some(images.path())).unwrap();
        let uri = "123456789012.dkr.ecr.us-east-1.amazonaws.com/team/app:v1";
        let command = async |revision: &str| {
            cache
                .function_image(uri, revision, Arch::Arm64)
                .await
                .map(|image| image.config.cmd.join(" "))
        };

        deploy("one", "arm64");
        assert_eq!(command("r1").await.unwrap(), "one");
        deploy("two", "arm64");
        assert_eq!(command("r1").await.unwrap(), "one");
        assert_eq!(command("r2").await.unwrap(), "two");

        // An image for another architecture is refused, and asked for again.
        deploy("three", "amd64");
        assert_eq!(
            command("r3").await,
            Err(StubReason::ArchitectureUnsupported)
        );
        deploy("three", "arm64");
        assert_eq!(command("r3").await.unwrap(), "three");

        for other in ["team/app:v2", "team/../app:v1", "other:v1"] {
            assert_eq!(
                cache.function_image(other, "r1", Arch::Arm64).await,
                Err(StubReason::ImageUnavailable),
                "{other}"
            );
        }
    }

    #[tokio::test]
    async fn function_images_come_from_the_function_registry() {
        let registry = crate::oci::registry::tests::start().await;
        let cache_dir = tempfile::tempdir().unwrap();
        let open = |function_registry: Option<&str>| {
            // The base image registry must not be asked.
            ImageCache::open(cache_dir.path(), Some("http://127.0.0.1:9"), None)
                .unwrap()
                .with_function_registry(function_registry)
        };
        let repository = "123456789012.dkr.ecr.us-east-1.amazonaws.com/lambda/nodejs";
        let tagged = format!("{repository}:22");
        assert_eq!(
            open(None).function_image(&tagged, "r1", Arch::Arm64).await,
            Err(StubReason::ImageUnavailable),
            "the host in the URI is not contacted"
        );

        let cache = open(Some(&registry.base));
        let image = cache
            .function_image(&tagged, "r1", Arch::Arm64)
            .await
            .unwrap();
        assert_eq!(std::fs::read(image.rootfs.join("hello")).unwrap(), b"hi");
        assert_eq!(format!("sha256:{}", image.key), registry.arm_manifest);
        let pinned = format!("{repository}@{}", registry.arm_manifest);
        assert_eq!(
            cache
                .function_image(&pinned, "r1", Arch::Arm64)
                .await
                .unwrap(),
            image
        );
        assert_eq!(
            cache
                .function_image(&format!("{repository}:gone"), "r1", Arch::Arm64)
                .await,
            Err(StubReason::ImageUnavailable)
        );

        // A registry that does not answer must not bring an old image back
        // for a new revision, which would then keep it.
        assert_eq!(
            open(Some("http://127.0.0.1:9"))
                .function_image(&tagged, "r2", Arch::Arm64)
                .await,
            Err(StubReason::ImageUnavailable)
        );

        // What was pulled can be used again without the registry.
        assert_eq!(
            open(None)
                .function_image(&tagged, "r1", Arch::Arm64)
                .await
                .unwrap(),
            image
        );
    }

    #[test]
    fn stale_run_directories_are_pruned() {
        let cache_dir = tempfile::tempdir().unwrap();
        let old = cache_dir.path().join(CACHE_FORMAT).join("run/old");
        std::fs::create_dir_all(old.join("x")).unwrap();
        let past = SystemTime::now() - Duration::from_secs(2 * 24 * 60 * 60);
        std::fs::File::open(&old)
            .unwrap()
            .set_modified(past)
            .unwrap();
        let cache = ImageCache::open(cache_dir.path(), None, None).unwrap();
        assert!(!old.exists());
        assert!(cache.run_dir().is_dir());
    }
}
