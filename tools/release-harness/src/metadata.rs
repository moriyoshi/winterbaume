//! Workspace discovery via `cargo metadata` and `cargo locate-project`.
//!
//! Returns the publishable members with their declared dependencies, which
//! both the plan stage and the publish order ( [`topo_sort`] ) use.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

const CARGO_ENV: &str = "WB_CARGO";

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("cargo {cmd:?} failed with status {status}: {stderr}")]
    CargoFailed {
        cmd: &'static str,
        status: String,
        stderr: String,
    },
    #[error("cycle in workspace topological sort: {0:?}")]
    Cycle(Vec<String>),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Utf8(#[from] std::string::FromUtf8Error),
}

#[derive(Clone, Debug)]
pub struct CargoExe {
    path: OsString,
}

impl CargoExe {
    pub fn resolve(cli: Option<&OsString>) -> Self {
        if let Some(c) = cli {
            return Self { path: c.clone() };
        }
        if let Some(c) = env::var_os(CARGO_ENV) {
            return Self { path: c };
        }
        Self {
            path: OsString::from("cargo"),
        }
    }

    pub fn path(&self) -> &OsString {
        &self.path
    }

    /// Whether `cargo <name>` resolves to an installed subcommand, probed with
    /// a `--version` invocation. Callers use this to fall back or fail with an
    /// actionable "install it with ..." message instead of surfacing cargo's
    /// "no such command" error.
    pub fn has_subcommand(&self, name: &str) -> bool {
        Command::new(&self.path)
            .args([name, "--version"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}

#[derive(Deserialize)]
pub struct Metadata {
    pub workspace_members: Vec<String>,
    pub packages: Vec<Package>,
}

#[derive(Deserialize)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    pub manifest_path: PathBuf,
    /// `null` (publishable to all registries), `[]` (publish=false), or a list of registries.
    pub publish: Option<Vec<String>>,
    /// Direct dependencies declared in this package's Cargo.toml. Unlike the
    /// resolved graph, this includes *optional* deps that aren't activated by
    /// the current feature set — important for crates like the umbrella that
    /// declare every service crate as an optional dep.
    #[serde(default)]
    pub dependencies: Vec<Dep>,
}

#[derive(Deserialize)]
pub struct Dep {
    /// The dependency's *package* name. For renamed deps, `rename` is the
    /// local alias; this field always points at the upstream package.
    pub name: String,
    /// `None` for a normal dependency, `Some("build")` or `Some("dev")`.
    #[serde(default)]
    pub kind: Option<String>,
}

impl Dep {
    /// Whether crates.io needs this dependency to exist before the crate
    /// that declares it can be published: normal and build dependencies,
    /// optional ones included. Dev-dependencies do not count ( and may form
    /// cycles ).
    pub fn needed_to_publish(&self) -> bool {
        self.kind.as_deref() != Some("dev")
    }
}

impl Package {
    pub fn is_publishable(&self) -> bool {
        !matches!(self.publish.as_ref(), Some(v) if v.is_empty())
    }

    /// Directory containing this package's Cargo.toml.
    pub fn dir(&self) -> &Path {
        self.manifest_path
            .parent()
            .expect("manifest_path always has a parent")
    }
}

pub fn workspace_root(cargo: &CargoExe) -> Result<PathBuf, Error> {
    let out = Command::new(cargo.path())
        .args(["locate-project", "--workspace", "--message-format", "plain"])
        .output()?;
    if !out.status.success() {
        return Err(Error::CargoFailed {
            cmd: "locate-project",
            status: out.status.to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    let mut path = PathBuf::from(String::from_utf8(out.stdout)?.trim());
    path.pop();
    Ok(path)
}

pub fn cargo_metadata(cargo: &CargoExe, root: &Path) -> Result<Metadata, Error> {
    let out = Command::new(cargo.path())
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()?;
    if !out.status.success() {
        return Err(Error::CargoFailed {
            cmd: "metadata",
            status: out.status.to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

/// Members in the workspace that are publishable to crates.io.
pub fn publishable_members(meta: &Metadata) -> Vec<&Package> {
    let members: BTreeSet<&str> = meta.workspace_members.iter().map(|s| s.as_str()).collect();
    meta.packages
        .iter()
        .filter(|p| members.contains(p.id.as_str()) && p.is_publishable())
        .collect()
}

/// Kahn-style topological sort over the supplied member subset, so dependants
/// are published after their workspace dependencies. Edges outside the subset
/// are dropped — the caller is responsible for ordering any prerequisite
/// publish that lives outside the subset.
///
/// The edges are the *declared* normal and build dependencies, optional ones
/// included: crates.io requires every one of them to exist, but the resolved
/// graph of `cargo metadata` leaves out optional dependencies whose features
/// are off. Sorting by the resolved graph put the umbrella crate, which
/// declares every service crate as optional, first ( 2026-12-01 release ).
pub fn topo_sort(members: &[&Package]) -> Result<Vec<String>, Error> {
    let names: BTreeSet<&str> = members.iter().map(|p| p.name.as_str()).collect();
    let deps: HashMap<String, BTreeSet<String>> = members
        .iter()
        .map(|p| {
            let edges = p
                .dependencies
                .iter()
                .filter(|d| d.needed_to_publish())
                .filter(|d| d.name != p.name && names.contains(d.name.as_str()))
                .map(|d| d.name.clone())
                .collect();
            (p.name.clone(), edges)
        })
        .collect();

    let mut indeg: HashMap<String, usize> =
        deps.iter().map(|(n, d)| (n.clone(), d.len())).collect();
    let mut rev: HashMap<String, BTreeSet<String>> = HashMap::new();
    for (n, ds) in &deps {
        for d in ds {
            rev.entry(d.clone()).or_default().insert(n.clone());
        }
    }

    let mut queue: VecDeque<String> = {
        let mut zero: Vec<String> = indeg
            .iter()
            .filter(|&(_, &d)| d == 0)
            .map(|(n, _)| n.clone())
            .collect();
        zero.sort();
        zero.into()
    };

    let mut order = Vec::with_capacity(deps.len());
    while let Some(n) = queue.pop_front() {
        if let Some(ms) = rev.get(&n) {
            for m in ms {
                let entry = indeg.get_mut(m).unwrap();
                *entry -= 1;
                if *entry == 0 {
                    queue.push_back(m.clone());
                }
            }
        }
        order.push(n);
    }

    if order.len() != deps.len() {
        let missing: Vec<String> = deps
            .keys()
            .filter(|n| !order.contains(n))
            .cloned()
            .collect();
        return Err(Error::Cycle(missing));
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(name: &str, deps: &[(&str, Option<&str>)]) -> Package {
        Package {
            id: format!("path+file:///ws/{name}#0.1.0"),
            name: name.to_string(),
            version: "0.1.0".to_string(),
            manifest_path: PathBuf::from(format!("/ws/{name}/Cargo.toml")),
            publish: None,
            dependencies: deps
                .iter()
                .map(|(dep, kind)| Dep {
                    name: dep.to_string(),
                    kind: kind.map(str::to_string),
                })
                .collect(),
        }
    }

    fn position(order: &[String], name: &str) -> usize {
        order.iter().position(|n| n == name).unwrap()
    }

    /// The umbrella crate declares every service crate as an optional
    /// dependency: it must still come after all of them.
    #[test]
    fn optional_and_build_dependencies_come_first() {
        let packages = [
            package("umbrella", &[("svc-a", None), ("svc-b", None)]),
            package("svc-a", &[("core", None)]),
            package("svc-b", &[("core", None), ("codegen", Some("build"))]),
            package("codegen", &[]),
            package("core", &[]),
        ];
        let members: Vec<&Package> = packages.iter().collect();
        let order = topo_sort(&members).unwrap();
        assert_eq!(order.len(), 5);
        assert!(position(&order, "core") < position(&order, "svc-a"));
        assert!(position(&order, "codegen") < position(&order, "svc-b"));
        for svc in ["svc-a", "svc-b"] {
            assert!(
                position(&order, svc) < position(&order, "umbrella"),
                "{order:?}"
            );
        }
    }

    /// Dev-dependencies need not be published first, and a crate whose tests
    /// use one of its dependants would otherwise be a cycle.
    #[test]
    fn dev_dependencies_neither_order_nor_cycle() {
        let packages = [
            package("core", &[("svc", Some("dev"))]),
            package("svc", &[("core", None)]),
        ];
        let members: Vec<&Package> = packages.iter().collect();
        assert_eq!(topo_sort(&members).unwrap(), ["core", "svc"]);
    }

    #[test]
    fn dependencies_outside_the_subset_are_ignored() {
        let packages = [package("svc", &[("core", None), ("serde", None)])];
        let members: Vec<&Package> = packages.iter().collect();
        assert_eq!(topo_sort(&members).unwrap(), ["svc"]);
    }
}
