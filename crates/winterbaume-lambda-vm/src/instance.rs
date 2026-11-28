//! One execution environment: a container in a shared microVM, the
//! Runtime API it talks to, and its console output.

use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use tokio::sync::{OwnedSemaphorePermit, oneshot};
use winterbaume_lambda::execution::{frame_log, runtime_error};
use winterbaume_lambda::{InvocationOutcome, StubReason};

use crate::guest::EnvSpec;
use crate::proto::NO_BOOTSTRAP_EXIT;
use crate::runtime_api::{PendingInvocation, RuntimeApi, RuntimeOutcome, SubmitError};
use crate::vm::{Console, Environment, Reservation};

/// How long to keep collecting console output after an invocation ends.
const LOG_GRACE: Duration = Duration::from_millis(50);

/// What one invocation is.
pub(crate) struct Call {
    pub request_id: String,
    pub invoked_function_arn: String,
    pub payload: Bytes,
    pub client_context: Option<String>,
    pub timeout: Duration,
    pub function_version: String,
    pub memory_size: u32,
}

pub(crate) struct Instance {
    api: RuntimeApi,
    environment: Environment,
    console: Arc<Console>,
    init_timeout: Duration,
    pub(crate) last_used: Instant,
    pub(crate) generation: u64,
    /// Set when the environment must not be reused.
    pub(crate) poisoned: bool,
    _permits: Vec<OwnedSemaphorePermit>,
}

impl Instance {
    /// Start an environment of `spec` in the VM of `reservation`.
    pub(crate) async fn start(
        reservation: Reservation,
        spec: EnvSpec,
        wants_aws: bool,
        init_timeout: Duration,
        generation: u64,
        permits: Vec<OwnedSemaphorePermit>,
    ) -> Result<Self, StubReason> {
        let vm = reservation.vm().clone();
        let (environment, api) = vm.start_environment(spec, wants_aws, reservation).await?;
        Ok(Self {
            api,
            console: environment.console().clone(),
            environment,
            init_timeout,
            last_used: Instant::now(),
            generation,
            poisoned: false,
            _permits: permits,
        })
    }

    /// The process id of the VM the environment runs in.
    pub(crate) fn vm_pid(&self) -> Option<u32> {
        self.environment.vm_pid()
    }

    /// Whether the environment can take another invocation.
    pub(crate) fn is_usable(&self) -> bool {
        !self.poisoned && !self.environment.has_exited()
    }

    /// Run one invocation to completion.
    pub(crate) async fn invoke(&mut self, call: Call) -> InvocationOutcome {
        let started = Instant::now();
        let request_id = call.request_id.clone();
        let deadline_ms =
            chrono::Utc::now().timestamp_millis().max(0) as u64 + call.timeout.as_millis() as u64;
        let submitted = self.api.submit(PendingInvocation {
            request_id: request_id.clone(),
            payload: call.payload.clone(),
            deadline_ms,
            invoked_function_arn: call.invoked_function_arn.clone(),
            trace_id: trace_id(),
            client_context: decoded_client_context(call.client_context.as_deref()),
        });
        let (payload, error) = match submitted {
            Ok(rx) => self.wait(rx, &call).await,
            Err(SubmitError::InitFailed) => {
                self.poisoned = true;
                let (_, body) = self.api.init_error().unwrap_or_default();
                (body, true)
            }
            Err(SubmitError::Busy) => {
                self.poisoned = true;
                (
                    runtime_error(&request_id, "Runtime.ExitError", "The environment is busy"),
                    true,
                )
            }
        };
        if !self.poisoned {
            self.last_used = Instant::now();
        }
        tokio::time::sleep(LOG_GRACE).await;
        let output = self.console.take();
        let log_tail = frame_log(
            &request_id,
            &call.function_version,
            &output,
            started.elapsed(),
            call.memory_size,
        );
        tracing::debug!(
            %request_id,
            function_error = error,
            "Lambda invocation finished\n{}",
            String::from_utf8_lossy(&log_tail)
        );
        if error {
            InvocationOutcome::unhandled(payload, log_tail)
        } else {
            InvocationOutcome::success(payload, log_tail)
        }
    }

    /// The payload and whether it is an error document.
    async fn wait(
        &mut self,
        mut rx: oneshot::Receiver<RuntimeOutcome>,
        call: &Call,
    ) -> (Bytes, bool) {
        let request_id = &call.request_id;
        let mut exit = self.environment.exit();
        let mut handed_out = self.api.handed_out();

        // Until the runtime picks the invocation up it is initialising ( on
        // a new environment ) and the function's timeout has not started.
        let picked_up = tokio::time::timeout(self.init_timeout, async {
            tokio::select! {
                _ = handed_out.wait_for(|id| id.as_deref() == Some(request_id.as_str())) => None,
                outcome = &mut rx => Some(outcome.ok()),
                _ = exit.wait_for(Option::is_some) => Some(rx.try_recv().ok()),
            }
        })
        .await;
        let early = match picked_up {
            Ok(None) => None,
            Ok(Some(outcome)) => Some(outcome),
            Err(_) => {
                self.poisoned = true;
                self.api.abandon();
                return (
                    runtime_error(
                        request_id,
                        "Runtime.Unknown",
                        &format!(
                            "The runtime did not initialise within {:.2} seconds",
                            self.init_timeout.as_secs_f64()
                        ),
                    ),
                    true,
                );
            }
        };

        let outcome = match early {
            Some(outcome) => outcome,
            None => tokio::select! {
                outcome = &mut rx => outcome.ok(),
                // A result posted just before the exit still counts.
                _ = exit.wait_for(Option::is_some) => rx.try_recv().ok(),
                _ = tokio::time::sleep(call.timeout) => {
                    self.poisoned = true;
                    self.api.abandon();
                    self.environment.kill();
                    let seconds = call.timeout.as_secs_f64();
                    self.console.push(
                        format!(
                            "{} {request_id} Task timed out after {seconds:.2} seconds\n",
                            chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ"),
                        )
                        .as_bytes(),
                    );
                    return (
                        runtime_error(
                            request_id,
                            "Sandbox.Timedout",
                            &format!("Task timed out after {seconds:.2} seconds"),
                        ),
                        true,
                    );
                }
            },
        };

        match outcome {
            Some(RuntimeOutcome::Response(body)) => (body, false),
            Some(RuntimeOutcome::FunctionError { body, .. }) => (body, true),
            Some(RuntimeOutcome::InitError { body, .. }) => {
                self.poisoned = true;
                (body, true)
            }
            Some(RuntimeOutcome::ResponseTooLarge) => (
                Bytes::from(
                    serde_json::json!({
                        "errorMessage": format!(
                            "Response payload size exceeded maximum allowed payload size ({} bytes).",
                            crate::runtime_api::MAX_RESPONSE_BYTES
                        ),
                        "errorType": "Function.ResponseSizeTooLarge",
                    })
                    .to_string(),
                ),
                true,
            ),
            None => {
                self.poisoned = true;
                // Let the agent report the exit status.
                let _ = tokio::time::timeout(Duration::from_secs(1), exit.wait_for(Option::is_some)).await;
                let info = *exit.borrow();
                let never_polled = *self.api.polls().borrow() == 0;
                let code = info.and_then(|e| e.code);
                if never_polled && code == Some(NO_BOOTSTRAP_EXIT) {
                    return (
                        runtime_error(
                            request_id,
                            "Runtime.InvalidEntrypoint",
                            "Couldn't find valid bootstrap(s)",
                        ),
                        true,
                    );
                }
                let message = match (code, info.and_then(|e| e.signal)) {
                    (Some(0), _) => "Runtime exited without providing a reason".to_string(),
                    (Some(code), _) => format!("Runtime exited with error: exit status {code}"),
                    (None, Some(signal)) => {
                        format!("Runtime exited with error: signal: {}", signal_name(signal))
                    }
                    (None, None) => "Runtime exited with error: signal: killed".to_string(),
                };
                (runtime_error(request_id, "Runtime.ExitError", &message), true)
            }
        }
    }
}

/// Go's names for signals, which Lambda's messages use.
fn signal_name(signal: i32) -> String {
    match signal {
        6 => "aborted".to_string(),
        9 => "killed".to_string(),
        11 => "segmentation fault".to_string(),
        15 => "terminated".to_string(),
        other => format!("signal {other}"),
    }
}

fn trace_id() -> String {
    let id = uuid::Uuid::new_v4().simple().to_string();
    format!(
        "Root=1-{:08x}-{};Parent={};Sampled=0",
        chrono::Utc::now().timestamp(),
        &id[..24],
        &id[16..32]
    )
}

fn decoded_client_context(header: Option<&str>) -> Option<String> {
    winterbaume_lambda::execution::decode_client_context(header).map(|v| v.to_string())
}
