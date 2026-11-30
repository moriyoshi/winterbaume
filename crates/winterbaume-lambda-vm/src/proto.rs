//! What the executor and the VM helper say to each other.
//!
//! The executor writes one JSON [`VmSpec`] to the helper's stdin and closes
//! it.  The helper answers with exactly one status line on stderr ( see
//! [`HelperStatus`] ) before it boots the VM; everything the helper's stdout
//! and stderr carry after that is the guest's console: the kernel's and the
//! guest agent's diagnostics, not functions' output, which the agent sends
//! over its control connection ( [`crate::guest`] ).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Prefix of the helper's status line.  The record separator keeps it from
/// being mistaken for guest output.
pub const STATUS_PREFIX: &str = "\u{1e}winterbaume-lambda-vm ";

/// Path of the guest agent inside the guest: an in-memory overlay file of
/// the VM's root, which libkrun runs as the guest's workload.
pub const AGENT_PATH: &str = "/winterbaume-agent";

/// A host directory the guest mounts read-only, with virtio-fs, at
/// [`crate::guest::share_mount_point`] of its tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Share {
    pub tag: String,
    pub host_path: PathBuf,
}

/// A guest vsock port that libkrun connects to the Unix socket
/// `host_socket` on the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forward {
    pub vsock_port: u32,
    pub host_socket: PathBuf,
}

/// One microVM to boot.  It runs the guest agent, which runs the VM's
/// execution environments as containers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VmSpec {
    /// libkrun to load instead of searching the default locations.
    #[serde(default)]
    pub libkrun: Option<PathBuf>,
    /// Host directory that becomes the guest's root file system, read-only:
    /// little more than the mount points the agent needs.
    pub root: PathBuf,
    /// Host directories the agent mounts.
    #[serde(default)]
    pub shares: Vec<Share>,
    pub vcpus: u8,
    pub ram_mib: u32,
    /// libkrun log level ( 0 off .. 5 trace ).
    #[serde(default)]
    pub log_level: u32,
    /// Only check that a VM could be started ( libkrun loads, the
    /// hypervisor is usable ), report and exit.
    #[serde(default)]
    pub probe: bool,
    /// The guest agent binary, built for the guest's architecture.
    #[serde(default)]
    pub agent: Option<PathBuf>,
    /// Guest vsock ports connected to host Unix sockets.
    #[serde(default)]
    pub forwards: Vec<Forward>,
    /// Give the guest the host's network ( libkrun's transparent socket
    /// impersonation ).  Without it the guest can reach nothing but the
    /// forwarded ports.
    #[serde(default)]
    pub network: bool,
}

impl VmSpec {
    /// A spec that only probes.
    pub fn probe(libkrun: Option<PathBuf>) -> Self {
        Self {
            libkrun,
            root: PathBuf::new(),
            shares: Vec::new(),
            vcpus: 1,
            ram_mib: 128,
            log_level: 0,
            probe: true,
            agent: None,
            forwards: Vec::new(),
            network: false,
        }
    }
}

/// The helper's status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelperStatus {
    /// The VM is configured and about to boot.
    Booting,
    /// The VM could not be started; nothing ran.  `reason` is a stub reason
    /// value ( `libkrun-unavailable`, `vm-unavailable`, ... ).
    Failed { reason: String, message: String },
}

impl HelperStatus {
    pub fn to_line(&self) -> String {
        match self {
            HelperStatus::Booting => format!("{STATUS_PREFIX}booting\n"),
            HelperStatus::Failed { reason, message } => {
                let message = message.replace(['\n', '\r'], " ");
                format!("{STATUS_PREFIX}failed {reason} {message}\n")
            }
        }
    }

    /// Parse a status line ( with or without its newline ).
    pub fn parse(line: &str) -> Option<Self> {
        let rest = line
            .trim_end_matches(['\n', '\r'])
            .strip_prefix(STATUS_PREFIX)?;
        if rest == "booting" {
            return Some(HelperStatus::Booting);
        }
        let failed = rest.strip_prefix("failed ")?;
        let (reason, message) = failed.split_once(' ').unwrap_or((failed, ""));
        Some(HelperStatus::Failed {
            reason: reason.to_string(),
            message: message.to_string(),
        })
    }
}

/// The exit status of the runtime command when no bootstrap exists.
pub const NO_BOOTSTRAP_EXIT: i32 = 127;

/// The command that starts the runtime of an environment: it changes to the
/// working directory and runs the first bootstrap that exists.
pub fn bootstrap_command(bootstrap: &[String], workdir: &str) -> Vec<String> {
    let candidates: Vec<String> = bootstrap.iter().map(|b| shell_quote(b)).collect();
    let script = format!(
        "cd {} 2>/dev/null\nfor bootstrap in {}; do\n  if [ -x \"$bootstrap\" ]; then exec \"$bootstrap\"; fi\ndone\necho {} >&2\nexit {NO_BOOTSTRAP_EXIT}\n",
        shell_quote(workdir),
        candidates.join(" "),
        shell_quote(&format!(
            "Couldn't find valid bootstrap(s): [{}]",
            bootstrap.join(" ")
        ))
    );
    vec!["/bin/sh".to_string(), "-c".to_string(), script]
}

/// Quote `value` for a POSIX shell ( with `shlex`, which refuses only NUL,
/// which no path or message here can carry ).
pub fn shell_quote(value: &str) -> String {
    shlex::try_quote(&value.replace('\0', ""))
        .map(|quoted| quoted.into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_lines_round_trip() {
        for status in [
            HelperStatus::Booting,
            HelperStatus::Failed {
                reason: "vm-unavailable".to_string(),
                message: "cannot open /dev/kvm".to_string(),
            },
        ] {
            assert_eq!(HelperStatus::parse(&status.to_line()), Some(status));
        }
        assert_eq!(HelperStatus::parse("booting\n"), None);
        assert_eq!(
            HelperStatus::parse(
                &HelperStatus::Failed {
                    reason: "x".into(),
                    message: "two\nlines".into()
                }
                .to_line()
            ),
            Some(HelperStatus::Failed {
                reason: "x".into(),
                message: "two lines".into()
            })
        );
    }

    #[test]
    fn the_bootstrap_command_tries_each_bootstrap() {
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("bootstrap");
        std::fs::write(&fake, "#!/bin/sh\nprintf '%s|%s' \"$A\" \"$(pwd)\"\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let workdir = std::fs::canonicalize(dir.path()).unwrap();
        let command = bootstrap_command(
            &["/nonexistent/bootstrap".into(), fake.display().to_string()],
            &workdir.display().to_string(),
        );
        assert_eq!(command[..2], ["/bin/sh", "-c"]);
        let out = std::process::Command::new(&command[0])
            .args(&command[1..])
            .env("A", "it's $HOME")
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!("it's $HOME|{}", workdir.display())
        );

        let command = bootstrap_command(&["/nonexistent/it's".into()], "/nonexistent");
        let out = std::process::Command::new(&command[0])
            .args(&command[1..])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(NO_BOOTSTRAP_EXIT));
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("Couldn't find valid bootstrap(s): [/nonexistent/it's]")
        );
    }
}
