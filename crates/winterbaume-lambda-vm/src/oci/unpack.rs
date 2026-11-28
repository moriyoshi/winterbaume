//! Unpacking an image's layers into a root file system tree on the host,
//! with `ocirender`: it merges the layers ( whiteouts, opaque directories,
//! hard links ) into one stream that the `tar` crate unpacks, refusing
//! entries that would land outside the tree.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use ocirender::{ImageSpec, LayerMeta, StreamingPacker};

use super::OciError;

/// Unpack `layers` ( paths and media types, lowest first ) into a new tree
/// at `rootfs`.
///
/// Ownership is not applied.  Afterwards every directory is given owner
/// read, write and search permission ( so that the tree can be removed ),
/// every file owner read permission ( the VMs read the tree as this user ),
/// and setuid / setgid bits are dropped.
pub async fn unpack_layers(rootfs: &Path, layers: &[(PathBuf, String)]) -> Result<(), OciError> {
    let metas = layers
        .iter()
        .enumerate()
        .map(|(index, (_, media_type))| LayerMeta {
            index,
            media_type: media_type.clone(),
        })
        .collect();
    let packer = StreamingPacker::new(
        metas,
        ImageSpec::Dir {
            path: rootfs.to_path_buf(),
        },
        None,
    );
    for (index, (path, _)) in layers.iter().enumerate() {
        if let Err(e) = packer.notify_layer_ready(index, path.clone()).await {
            // The packer stopped: its own error says why.
            return Err(packer
                .finish()
                .await
                .err()
                .map_or_else(|| unpack_error(e), unpack_error));
        }
    }
    packer.finish().await.map_err(unpack_error)?;
    let rootfs = rootfs.to_path_buf();
    tokio::task::spawn_blocking(move || make_accessible(&rootfs))
        .await
        .map_err(|e| OciError::Io(std::io::Error::other(e)))?
}

fn unpack_error(e: ocirender::Error) -> OciError {
    OciError::Invalid(format!("cannot unpack the image: {e}"))
}

fn make_accessible(rootfs: &Path) -> Result<(), OciError> {
    let walker = walkdir::WalkDir::new(rootfs).follow_links(false);
    for entry in walker {
        let entry = entry.map_err(|e| OciError::Io(e.into()))?;
        let file_type = entry.file_type();
        let required = if file_type.is_dir() {
            0o700
        } else if file_type.is_file() {
            0o400
        } else {
            continue;
        };
        let mode = entry
            .metadata()
            .map_err(|e| OciError::Io(e.into()))?
            .permissions()
            .mode()
            & 0o7777;
        let wanted = (mode & !0o6000) | required;
        if wanted != mode {
            std::fs::set_permissions(entry.path(), std::fs::Permissions::from_mode(wanted))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    enum Item<'a> {
        File(&'a str, &'a [u8], u32),
        Dir(&'a str),
        Symlink(&'a str, &'a str),
        Hardlink(&'a str, &'a str),
    }

    fn header(kind: tar::EntryType, mode: u32, size: u64) -> tar::Header {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_mode(mode);
        header.set_size(size);
        header.set_uid(0);
        header.set_gid(0);
        header
    }

    /// Build a layer file; `raw_names` writes names verbatim ( bypassing
    /// the `tar` crate's own `..` checks ) to test hostile archives.
    fn layer(dir: &Path, name: &str, items: &[Item<'_>], gzip: bool) -> PathBuf {
        let mut builder = tar::Builder::new(Vec::new());
        for item in items {
            match item {
                Item::File(path, data, mode) => {
                    let mut h = header(tar::EntryType::Regular, *mode, data.len() as u64);
                    set_raw_name(&mut h, path);
                    h.set_cksum();
                    builder.append(&h, *data).unwrap();
                }
                Item::Dir(path) => {
                    let mut h = header(tar::EntryType::Directory, 0o755, 0);
                    set_raw_name(&mut h, path);
                    h.set_cksum();
                    builder.append(&h, std::io::empty()).unwrap();
                }
                Item::Symlink(path, target) => {
                    let mut h = header(tar::EntryType::Symlink, 0o777, 0);
                    set_raw_name(&mut h, path);
                    set_raw_link(&mut h, target);
                    h.set_cksum();
                    builder.append(&h, std::io::empty()).unwrap();
                }
                Item::Hardlink(path, target) => {
                    let mut h = header(tar::EntryType::Link, 0o644, 0);
                    set_raw_name(&mut h, path);
                    set_raw_link(&mut h, target);
                    h.set_cksum();
                    builder.append(&h, std::io::empty()).unwrap();
                }
            }
        }
        let bytes = builder.into_inner().unwrap();
        let out = dir.join(name);
        if gzip {
            let mut encoder =
                flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            encoder.write_all(&bytes).unwrap();
            fs::write(&out, encoder.finish().unwrap()).unwrap();
        } else {
            fs::write(&out, bytes).unwrap();
        }
        out
    }

    fn set_raw_name(header: &mut tar::Header, name: &str) {
        let gnu = header.as_gnu_mut().unwrap();
        gnu.name = [0; 100];
        gnu.name[..name.len()].copy_from_slice(name.as_bytes());
    }

    fn set_raw_link(header: &mut tar::Header, name: &str) {
        let gnu = header.as_gnu_mut().unwrap();
        gnu.linkname = [0; 100];
        gnu.linkname[..name.len()].copy_from_slice(name.as_bytes());
    }

    fn mode_of(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
    }

    fn setup() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("rootfs");
        (dir, root)
    }

    const TAR: &str = "application/vnd.oci.image.layer.v1.tar";
    const GZIP: &str = "application/vnd.oci.image.layer.v1.tar+gzip";
    const DOCKER_GZIP: &str = "application/vnd.docker.image.rootfs.diff.tar.gzip";

    async fn unpack(root: &Path, layers: &[(&PathBuf, &str)]) -> Result<(), OciError> {
        let layers: Vec<_> = layers
            .iter()
            .map(|(p, m)| ((*p).clone(), m.to_string()))
            .collect();
        unpack_layers(root, &layers).await
    }

    #[tokio::test]
    async fn layers_stack_with_whiteouts() {
        let (dir, root) = setup();
        let base = layer(
            dir.path(),
            "base.tar.gz",
            &[
                Item::Dir("etc/"),
                Item::File("etc/hostname", b"base", 0o644),
                Item::File("etc/gone", b"x", 0o644),
                Item::Dir("opt/app/"),
                Item::File("opt/app/old", b"old", 0o644),
                Item::File("bin/tool", b"#!", 0o4755),
                Item::Symlink("bin/sh", "busybox"),
                Item::Hardlink("bin/tool2", "bin/tool"),
            ],
            true,
        );
        let upper = layer(
            dir.path(),
            "upper.tar",
            &[
                Item::File("etc/hostname", b"upper", 0o644),
                Item::File("etc/.wh.gone", b"", 0o644),
                Item::File("opt/app/new", b"new", 0o644),
                Item::File("opt/app/.wh..wh..opq", b"", 0o644),
            ],
            false,
        );
        unpack(&root, &[(&base, GZIP), (&upper, TAR)])
            .await
            .unwrap();
        assert_eq!(fs::read(root.join("etc/hostname")).unwrap(), b"upper");
        assert_eq!(
            fs::read_link(root.join("bin/sh")).unwrap(),
            PathBuf::from("busybox")
        );
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(mode_of(&root.join("bin/tool")), 0o755, "setuid is dropped");
            assert_eq!(
                fs::metadata(root.join("bin/tool")).unwrap().ino(),
                fs::metadata(root.join("bin/tool2")).unwrap().ino()
            );
        }
        assert!(!root.join("etc/gone").exists());
        assert!(
            !root.join("opt/app/old").exists(),
            "opaque dir hides lower content"
        );
        assert_eq!(fs::read(root.join("opt/app/new")).unwrap(), b"new");
        assert!(!root.join("opt/app/.wh..wh..opq").exists());
    }

    #[tokio::test]
    async fn entries_cannot_escape_the_root() {
        let (dir, root) = setup();
        let escape = layer(
            dir.path(),
            "escape.tar",
            &[Item::File("../x", b"x", 0o644)],
            false,
        );
        let _ = unpack(&root, &[(&escape, TAR)]).await;
        assert!(!dir.path().join("x").exists());

        // Through symbolic links out of the tree.
        let (dir, root) = setup();
        let outside = dir.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let through = layer(
            dir.path(),
            "through.tar",
            &[
                Item::Symlink("evil", outside.to_str().unwrap()),
                Item::File("evil/marker", b"m", 0o644),
                Item::Symlink("up", "../outside"),
                Item::File("up/marker2", b"m", 0o644),
            ],
            false,
        );
        let _ = unpack(&root, &[(&through, TAR)]).await;
        assert!(!outside.join("marker").exists());
        assert!(!outside.join("marker2").exists());

        // Hard links must point at files inside the root.
        let (dir, root) = setup();
        fs::write(dir.path().join("secret"), b"secret").unwrap();
        let hard = layer(
            dir.path(),
            "hard.tar",
            &[Item::Hardlink("stolen", "../secret")],
            false,
        );
        let _ = unpack(&root, &[(&hard, TAR)]).await;
        assert!(fs::read(root.join("stolen")).map_or(true, |b| b != b"secret"));
    }

    #[tokio::test]
    async fn relative_directory_links_are_kept() {
        let (dir, root) = setup();
        let l = layer(
            dir.path(),
            "lib.tar.gz",
            &[
                Item::Dir("usr/lib64/"),
                Item::File("usr/lib64/libc.so", b"elf", 0o755),
                Item::Symlink("lib64", "usr/lib64"),
            ],
            true,
        );
        unpack(&root, &[(&l, DOCKER_GZIP)]).await.unwrap();
        assert_eq!(fs::read(root.join("lib64/libc.so")).unwrap(), b"elf");
        assert!(
            fs::symlink_metadata(root.join("lib64"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    /// A layer that writes through a lower layer's directory link ( which
    /// image builders do not produce: they record the real path ) is refused
    /// rather than followed.
    #[tokio::test]
    async fn writes_through_directory_links_are_refused() {
        let (dir, root) = setup();
        let lower = layer(
            dir.path(),
            "lower.tar.gz",
            &[Item::Dir("usr/lib64/"), Item::Symlink("lib64", "usr/lib64")],
            true,
        );
        let upper = layer(
            dir.path(),
            "upper.tar",
            &[Item::File("lib64/libc.so", b"elf", 0o755)],
            false,
        );
        assert!(matches!(
            unpack(&root, &[(&lower, DOCKER_GZIP), (&upper, TAR)])
                .await
                .unwrap_err(),
            OciError::Invalid(_)
        ));
    }

    #[tokio::test]
    async fn unknown_media_types_are_rejected() {
        let (dir, root) = setup();
        let l = layer(dir.path(), "z.tar", &[Item::Dir("a/")], false);
        assert!(matches!(
            unpack(&root, &[(&l, "application/x-unknown")])
                .await
                .unwrap_err(),
            OciError::Invalid(_)
        ));
    }

    #[tokio::test]
    async fn modification_times_are_kept() {
        let (dir, root) = setup();
        let mut builder = tar::Builder::new(Vec::new());
        let mut h = header(tar::EntryType::Regular, 0o644, 3);
        h.set_mtime(1_600_000_000);
        builder
            .append_data(&mut h, "lib/core.jar", &b"jar"[..])
            .unwrap();
        let path = dir.path().join("mtime.tar");
        fs::write(&path, builder.into_inner().unwrap()).unwrap();
        unpack(&root, &[(&path, TAR)]).await.unwrap();
        let modified = fs::metadata(root.join("lib/core.jar"))
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(
            modified,
            std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000)
        );
    }

    #[tokio::test]
    async fn modes_stay_manageable() {
        let (dir, root) = setup();
        let mut builder = tar::Builder::new(Vec::new());
        let mut h = header(tar::EntryType::Directory, 0o500, 0);
        set_raw_name(&mut h, "locked/");
        h.set_cksum();
        builder.append(&h, std::io::empty()).unwrap();
        let mut h = header(tar::EntryType::Regular, 0o000, 1);
        set_raw_name(&mut h, "locked/f");
        h.set_cksum();
        builder.append(&h, &b"z"[..]).unwrap();
        let path = dir.path().join("modes.tar");
        fs::write(&path, builder.into_inner().unwrap()).unwrap();
        unpack(&root, &[(&path, TAR)]).await.unwrap();
        assert_eq!(mode_of(&root.join("locked")), 0o700);
        assert_eq!(mode_of(&root.join("locked/f")), 0o400);
    }
}
