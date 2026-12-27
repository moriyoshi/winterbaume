//! A stand-in for the VM helper that boots no VM: it plays the guest agent
//! on the host, speaking its control protocol, and runs each execution
//! environment as a thread that plays a Lambda runtime against the
//! executor's Runtime API, so that the executor can be tested where there
//! is no hypervisor.
//!
//! The function's handler string ( for a container-image function, which has
//! no package, the last argument of its process ) says what the "function"
//! does:
//!
//! | handler            | behaviour                                              |
//! |--------------------|--------------------------------------------------------|
//! | `echo`             | returns `{event, env, requestId, arn, vm, ...}`          |
//! | `count`            | returns how many invocations this environment served   |
//! | `file:<path>`      | returns the content of `/var/task/<path>`              |
//! | `log:<text>`       | prints `<text>`, then behaves like `echo`              |
//! | `error:<type>`     | posts an error of that type                            |
//! | `init-error`       | posts `/init/error` and exits                          |
//! | `exit:<code>`      | exits with that status after receiving the invocation  |
//! | `sleep`            | never answers                                          |
//! | `big`              | answers with more than 6 MB                            |
//! | `pid`              | returns the process id of the ( fake ) VM              |
//! | `aws:sts`          | calls STS `GetCallerIdentity` through the AWS endpoint |
//! | `no-bootstrap`     | exits 127 at once, as the bootstrap command does       |
//! | `start-fail`       | the agent cannot start the environment                 |
//!
//! The executor's probe gets a `booting` answer unless the helper was
//! started with `--probe-fail=<reason>`; `--fail=<reason>` makes every VM
//! fail to start that way.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use winterbaume_lambda_vm::guest::{
    self, AWS_ENDPOINT_VSOCK_PORT, CONTROL_VSOCK_PORT, EnvSpec, GuestMessage, HostMessage,
    PROTOCOL_VERSION, RUNTIME_API_VSOCK_PORT,
};
use winterbaume_lambda_vm::proto::{HelperStatus, NO_BOOTSTRAP_EXIT, VmSpec};

fn status(status: HelperStatus) {
    eprint!("{}", status.to_line());
    let _ = std::io::stderr().flush();
}

fn flag(name: &str) -> Option<String> {
    std::env::args().find_map(|a| a.strip_prefix(name).map(str::to_string))
}

#[derive(Clone)]
struct Control(Arc<Mutex<UnixStream>>);

impl Control {
    fn send(&self, message: &GuestMessage) {
        let mut line = serde_json::to_vec(message).unwrap();
        line.push(b'\n');
        let _ = self.0.lock().unwrap().write_all(&line);
    }
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

enum Stream {
    Unix(UnixStream),
    Tcp(std::net::TcpStream),
}

impl Stream {
    fn shutdown(&self) {
        let _ = match self {
            Stream::Unix(s) => s.shutdown(std::net::Shutdown::Both),
            Stream::Tcp(s) => s.shutdown(std::net::Shutdown::Both),
        };
    }
}

/// A running environment, as far as killing it goes.
#[derive(Default)]
struct Running {
    killed: AtomicBool,
    exited: AtomicBool,
    /// Its open connections, shut down when it is killed.
    streams: Mutex<Vec<Stream>>,
}

struct Env {
    vm: Arc<VmSpec>,
    spec: EnvSpec,
    control: Control,
    running: Arc<Running>,
}

impl Env {
    fn id(&self) -> &str {
        &self.spec.id
    }

    fn print(&self, text: &str) {
        self.control.send(&GuestMessage::Output {
            id: self.id().to_string(),
            data: guest::encode_base64(text.as_bytes()),
        });
    }

    fn finish(&self, code: Option<i32>, signal: Option<i32>) {
        if !self.running.exited.swap(true, Ordering::SeqCst) {
            self.control.send(&GuestMessage::Exited {
                id: self.id().to_string(),
                code,
                signal,
            });
        }
    }

    fn socket(&self, port: u32) -> Option<PathBuf> {
        self.vm
            .forwards
            .iter()
            .find(|f| f.vsock_port == port)
            .map(|f| f.host_socket.clone())
    }

    /// The host path of a guest path inside a share.
    fn host_path(&self, guest_path: &str) -> PathBuf {
        for share in &self.vm.shares {
            let mount = guest::share_mount_point(&share.tag);
            if let Some(rest) = guest_path.strip_prefix(&mount) {
                return share.host_path.join(rest.trim_start_matches('/'));
            }
        }
        PathBuf::from(guest_path)
    }

    /// A minimal HTTP/1.1 exchange over a new connection; `None` when the
    /// connection broke.  Without guest ports ( the host's network ) the
    /// connection goes to the address in the environment, as a guest's TCP
    /// connections go to the host.
    fn request(
        &self,
        port: u32,
        method: &str,
        path: &str,
        extra: &[(&str, &str)],
        body: &[u8],
    ) -> Option<(u16, HashMap<String, String>, Vec<u8>)> {
        let guest_port = if port == RUNTIME_API_VSOCK_PORT {
            self.spec.runtime_port
        } else {
            self.spec.aws_port
        };
        let mut stream: Box<dyn ReadWrite> = match guest_port {
            Some(_) => {
                let stream = UnixStream::connect(self.socket(port)?).ok()?;
                self.running
                    .streams
                    .lock()
                    .unwrap()
                    .push(Stream::Unix(stream.try_clone().ok()?));
                let mut stream: Box<dyn ReadWrite> = Box::new(stream);
                if port == RUNTIME_API_VSOCK_PORT {
                    stream
                        .write_all(format!("{}\n", self.id()).as_bytes())
                        .ok()?;
                }
                stream
            }
            None => {
                let variable = if port == RUNTIME_API_VSOCK_PORT {
                    "AWS_LAMBDA_RUNTIME_API"
                } else {
                    "AWS_ENDPOINT_URL"
                };
                let address = self
                    .spec
                    .env
                    .iter()
                    .find(|(k, _)| k == variable)?
                    .1
                    .trim_start_matches("http://")
                    .to_string();
                let stream = std::net::TcpStream::connect(address).ok()?;
                self.running
                    .streams
                    .lock()
                    .unwrap()
                    .push(Stream::Tcp(stream.try_clone().ok()?));
                Box::new(stream)
            }
        };
        if self.running.killed.load(Ordering::SeqCst) {
            return None;
        }
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (k, v) in extra {
            head.push_str(&format!("{k}: {v}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes()).ok()?;
        // A refused oversized body may close the connection early.
        let _ = stream.write_all(body);
        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();
        reader.read_line(&mut status_line).ok()?;
        let status = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())?;
        let mut headers = HashMap::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some((k, v)) = line.split_once(':') {
                headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
            }
        }
        let mut body = Vec::new();
        let _ = reader.read_to_end(&mut body);
        Some((status, headers, body))
    }

    fn post(&self, path: &str, error_type: Option<&str>, body: &[u8]) {
        let extra: Vec<(&str, &str)> = error_type
            .map(|t| vec![("Lambda-Runtime-Function-Error-Type", t)])
            .unwrap_or_default();
        self.request(RUNTIME_API_VSOCK_PORT, "POST", path, &extra, body);
    }

    fn run(&self) {
        let env: HashMap<String, String> = self.spec.env.iter().cloned().collect();
        let handler = match &self.spec.code {
            Some(_) => env.get("_HANDLER").cloned(),
            None => self.spec.args.last().cloned(),
        }
        .unwrap_or_default();
        if handler == "start-fail" {
            self.control.send(&GuestMessage::StartFailed {
                id: self.id().to_string(),
                message: "fake start failure".to_string(),
            });
            return;
        }
        self.control.send(&GuestMessage::Started {
            id: self.id().to_string(),
        });
        if handler == "no-bootstrap" {
            self.print("Couldn't find valid bootstrap(s): [/var/runtime/bootstrap]\n");
            return self.finish(Some(NO_BOOTSTRAP_EXIT), None);
        }
        self.print(&format!("fake runtime starting env={}\n", self.id()));
        if handler == "init-error" {
            self.post(
                "/2018-06-01/runtime/init/error",
                Some("Runtime.ImportModuleError"),
                br#"{"errorType":"Runtime.ImportModuleError","errorMessage":"Error: Cannot find module 'index'"}"#,
            );
            return self.finish(Some(1), None);
        }

        let mut served = 0u64;
        loop {
            let next = self.request(
                RUNTIME_API_VSOCK_PORT,
                "GET",
                "/2018-06-01/runtime/invocation/next",
                &[],
                b"",
            );
            let Some((200, headers, event)) = next else {
                let killed = self.running.killed.load(Ordering::SeqCst);
                return self.finish((!killed).then_some(2), killed.then_some(9));
            };
            served += 1;
            let id = headers
                .get("lambda-runtime-aws-request-id")
                .cloned()
                .unwrap_or_default();
            let response_path = format!("/2018-06-01/runtime/invocation/{id}/response");
            let error_path = format!("/2018-06-01/runtime/invocation/{id}/error");
            let event_json: serde_json::Value =
                serde_json::from_slice(&event).unwrap_or(serde_json::Value::Null);

            let echo = || {
                serde_json::json!({
                    "event": event_json,
                    "requestId": id,
                    "arn": headers.get("lambda-runtime-invoked-function-arn"),
                    "deadlineMs": headers.get("lambda-runtime-deadline-ms"),
                    "traceId": headers.get("lambda-runtime-trace-id"),
                    "clientContext": headers.get("lambda-runtime-client-context"),
                    "env": env,
                    "vm": {
                        "pid": std::process::id(),
                        "root": self.vm.root,
                        "vcpus": self.vm.vcpus,
                        "ramMib": self.vm.ram_mib,
                        "network": self.vm.network,
                        "forwards": self.vm.forwards.iter().map(|f| f.vsock_port).collect::<Vec<_>>(),
                        "agent": self.vm.agent,
                        "shares": self.vm.shares.iter().map(|s| &s.tag).collect::<Vec<_>>(),
                    },
                    "environment": {
                        "id": self.spec.id,
                        "rootfs": self.spec.rootfs,
                        "code": self.spec.code,
                        "args": self.spec.args,
                        "cwd": self.spec.cwd,
                        "memoryMib": self.spec.memory_mib,
                        "vcpus": self.spec.vcpus,
                        "tmpMib": self.spec.tmp_mib,
                        "runtimePort": self.spec.runtime_port,
                        "awsPort": self.spec.aws_port,
                    },
                })
                .to_string()
                .into_bytes()
            };

            if let Some(text) = handler.strip_prefix("log:") {
                self.print(&format!("{text}\n"));
                self.post(&response_path, None, &echo());
            } else if let Some(path) = handler.strip_prefix("file:") {
                let task = match &self.spec.code {
                    Some(code) => self.host_path(code),
                    None => self.host_path(&self.spec.rootfs).join("var/task"),
                };
                let content = std::fs::read_to_string(task.join(path))
                    .unwrap_or_else(|e| format!("error: {e}"));
                self.post(
                    &response_path,
                    None,
                    serde_json::to_string(&content).unwrap().as_bytes(),
                );
            } else if let Some(error_type) = handler.strip_prefix("error:") {
                let document = serde_json::json!({
                    "errorType": error_type,
                    "errorMessage": "fake failure",
                    "trace": ["at fake"],
                });
                self.post(
                    &error_path,
                    Some(error_type),
                    document.to_string().as_bytes(),
                );
            } else if let Some(code) = handler.strip_prefix("exit:") {
                return self.finish(Some(code.parse().unwrap_or(1)), None);
            } else {
                match handler.as_str() {
                    "count" => self.post(&response_path, None, served.to_string().as_bytes()),
                    "pid" => self.post(
                        &response_path,
                        None,
                        std::process::id().to_string().as_bytes(),
                    ),
                    "sleep" => {
                        while !self.running.killed.load(Ordering::SeqCst) {
                            std::thread::sleep(std::time::Duration::from_millis(20));
                        }
                        return self.finish(None, Some(9));
                    }
                    "big" => self.post(&response_path, None, &vec![b'1'; 7 * 1024 * 1024]),
                    // An STS GetCallerIdentity call through the AWS endpoint,
                    // as an SDK would send it ( the signature is not checked ).
                    "aws:sts" => {
                        let has_endpoint = self.spec.aws_port.is_some()
                            || self.spec.env.iter().any(|(k, _)| k == "AWS_ENDPOINT_URL");
                        let answer = has_endpoint.then(|| {
                            self.request(
                                AWS_ENDPOINT_VSOCK_PORT,
                                "POST",
                                "/",
                                &[
                                    ("Content-Type", "application/x-www-form-urlencoded"),
                                    (
                                        "Authorization",
                                        "AWS4-HMAC-SHA256 Credential=winterbaume/20260101/eu-west-1/sts/aws4_request, SignedHeaders=host, Signature=0",
                                    ),
                                ],
                                b"Action=GetCallerIdentity&Version=2011-06-15",
                            )
                        }).flatten();
                        let body = match answer {
                            Some((status, _, body)) => serde_json::json!({
                                "status": status,
                                "body": String::from_utf8_lossy(&body),
                            }),
                            None => serde_json::json!({ "status": 0, "body": "no AWS endpoint" }),
                        };
                        self.post(&response_path, None, body.to_string().as_bytes())
                    }
                    _ => self.post(&response_path, None, &echo()),
                }
            }
        }
    }
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let spec: VmSpec = serde_json::from_str(&input).expect("a VM spec");

    if spec.probe {
        match flag("--probe-fail=") {
            Some(reason) => {
                status(HelperStatus::Failed {
                    reason,
                    message: "fake probe failure".to_string(),
                });
                std::process::exit(70);
            }
            None => {
                status(HelperStatus::Booting);
                std::process::exit(0);
            }
        }
    }
    if let Some(reason) = flag("--fail=") {
        status(HelperStatus::Failed {
            reason,
            message: "fake failure".to_string(),
        });
        std::process::exit(70);
    }
    status(HelperStatus::Booting);
    println!("fake VM booting pid={}", std::process::id());

    let control_socket = spec
        .forwards
        .iter()
        .find(|f| f.vsock_port == CONTROL_VSOCK_PORT)
        .expect("the control port is forwarded")
        .host_socket
        .clone();
    let stream = UnixStream::connect(control_socket).expect("the executor listens");
    let control = Control(Arc::new(Mutex::new(stream.try_clone().unwrap())));
    control.send(&GuestMessage::Hello {
        version: PROTOCOL_VERSION,
    });
    let vm = Arc::new(spec);
    let running: Arc<Mutex<HashMap<String, Arc<Running>>>> = Arc::default();
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        match serde_json::from_str::<HostMessage>(&line).expect("a host message") {
            HostMessage::Start(spec) => {
                let state = Arc::new(Running::default());
                running
                    .lock()
                    .unwrap()
                    .insert(spec.id.clone(), state.clone());
                let env = Env {
                    vm: vm.clone(),
                    spec,
                    control: control.clone(),
                    running: state,
                };
                std::thread::spawn(move || env.run());
            }
            HostMessage::Kill { id } => {
                let Some(state) = running.lock().unwrap().remove(&id) else {
                    continue;
                };
                state.killed.store(true, Ordering::SeqCst);
                for stream in state.streams.lock().unwrap().drain(..) {
                    stream.shutdown();
                }
                if !state.exited.swap(true, Ordering::SeqCst) {
                    control.send(&GuestMessage::Exited {
                        id,
                        code: None,
                        signal: Some(9),
                    });
                }
            }
        }
    }
}
