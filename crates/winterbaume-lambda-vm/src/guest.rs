//! What the executor and the guest agent say to each other.
//!
//! The agent connects to vsock port [`CONTROL_VSOCK_PORT`] when the VM has
//! booted, says [`GuestMessage::Hello`], and from then on takes
//! [`HostMessage`]s and answers with [`GuestMessage`]s, one JSON document
//! per line each way.  Every execution environment of the VM is a container
//! the agent runs; messages about one carry its id.
//!
//! The guest agent compiles this file too ( it is outside the workspace and
//! includes it by path ), so it depends on nothing but serde and base64.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

/// Version of this protocol; the executor refuses an agent with another.
pub const PROTOCOL_VERSION: u32 = 2;

/// Vsock port of the Lambda Runtime API.  A connection starts with the
/// environment's id and a newline; the HTTP exchange follows.
pub const RUNTIME_API_VSOCK_PORT: u32 = 1000;
/// Vsock port of the AWS endpoint ( `AWS_ENDPOINT_URL` ).
pub const AWS_ENDPOINT_VSOCK_PORT: u32 = 1001;
/// Vsock port of the control connection.
pub const CONTROL_VSOCK_PORT: u32 = 1002;

/// Guest port of the Lambda Runtime API ( `AWS_LAMBDA_RUNTIME_API` ), as on
/// AWS.
pub const RUNTIME_API_GUEST_PORT: u16 = 9001;
/// Guest port of the AWS endpoint.
pub const AWS_ENDPOINT_GUEST_PORT: u16 = 4566;

/// Where the agent mounts the host directory shared with tag `tag`.
pub fn share_mount_point(tag: &str) -> String {
    format!("/mnt/{tag}")
}

/// One execution environment to start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvSpec {
    /// Unique within the VM; safe as a file name.
    pub id: String,
    /// Guest path of the image's root file system ( read-only ).
    pub rootfs: String,
    /// Guest path of the unpacked deployment package, mounted read-only at
    /// `/var/task`.  `None` for a container-image function, whose image has
    /// its code.
    pub code: Option<String>,
    /// The runtime process: program and arguments.
    pub args: Vec<String>,
    /// Its working directory, absolute.
    pub cwd: String,
    /// Its complete environment.
    pub env: Vec<(String, String)>,
    /// cgroup memory limit.
    pub memory_mib: u32,
    /// cgroup CPU limit, in whole CPUs.
    pub vcpus: u32,
    /// Size of the writable `/tmp`.
    pub tmp_mib: u32,
    /// Guest port to serve the Runtime API on, inside the environment.
    /// `None` with the host's network: the guest's TCP connections then go
    /// to the host, where the executor listens itself.
    pub runtime_port: Option<u16>,
    /// Guest port to serve the AWS endpoint on, if there is one.
    pub aws_port: Option<u16>,
    /// Content of `/etc/resolv.conf`.
    pub resolv_conf: Option<String>,
}

/// From the executor to the agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum HostMessage {
    /// Start an environment; answered with `Started` or `StartFailed`.
    Start(EnvSpec),
    /// Kill an environment's processes; answered with `Exited`.
    Kill { id: String },
}

/// From the agent to the executor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum GuestMessage {
    Hello {
        version: u32,
    },
    Started {
        id: String,
    },
    /// Nothing ran.
    StartFailed {
        id: String,
        message: String,
    },
    /// Console output ( stdout and stderr ) of an environment, base64.
    Output {
        id: String,
        data: String,
    },
    /// The environment's runtime process ended; its processes are gone.
    Exited {
        id: String,
        code: Option<i32>,
        signal: Option<i32>,
    },
    /// A diagnostic of the agent itself.
    Log {
        message: String,
    },
}

/// Standard base64 with padding.
pub fn encode_base64(data: &[u8]) -> String {
    STANDARD.encode(data)
}

/// The inverse of [`encode_base64`]; `None` for anything else.
pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    STANDARD.decode(text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_tagged_json() {
        let kill = HostMessage::Kill { id: "e1".into() };
        let text = serde_json::to_string(&kill).unwrap();
        assert_eq!(text, r#"{"type":"kill","id":"e1"}"#);
        assert_eq!(serde_json::from_str::<HostMessage>(&text).unwrap(), kill);
        let exited: GuestMessage =
            serde_json::from_str(r#"{"type":"exited","id":"e1","code":null,"signal":9}"#).unwrap();
        assert_eq!(
            exited,
            GuestMessage::Exited {
                id: "e1".into(),
                code: None,
                signal: Some(9)
            }
        );
    }
}
