//! Opt-in running of executions ( issue #97 ).
//!
//! Functions are invoked through the Lambda service of the same mock
//! environment, with a scripted [`LambdaExecutor`] in place of a microVM.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aws_sdk_lambda::primitives::Blob;
use aws_sdk_lambda::types::{FunctionCode, Runtime};
use aws_sdk_sfn::config::{BehaviorVersion, StalledStreamProtectionConfig};
use aws_sdk_sfn::error::ProvideErrorMetadata;
use aws_sdk_sfn::operation::describe_execution::DescribeExecutionOutput;
use aws_sdk_sfn::types::{ExecutionStatus, HistoryEvent, HistoryEventType, StateMachineType};
use bytes::Bytes;
use serde_json::{Value, json};
use winterbaume_core::{DispatcherHandle, MockAws, StatefulService as _};
use winterbaume_lambda::execution::BoxFuture;
use winterbaume_lambda::{
    FunctionTarget, InvocationOutcome, InvokeRequest, LambdaExecutor, LambdaService, StubReason,
};
use winterbaume_sfn::SfnService;

const REGION: &str = "ap-northeast-1";
const ROLE: &str = "arn:aws:iam::123456789012:role/role";
const FUNCTION: &str = "arn:aws:lambda:ap-northeast-1:123456789012:function:steps";

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

type Handler = Arc<dyn Fn(String, Value) -> BoxFuture<'static, Result<Value, Value>> + Send + Sync>;

/// Runs a closure in place of functions' code.
struct Scripted {
    handler: Handler,
    calls: Arc<Mutex<Vec<(String, Value)>>>,
}

impl LambdaExecutor for Scripted {
    fn prepare<'a>(&'a self, _: &'a FunctionTarget) -> BoxFuture<'a, Result<(), StubReason>> {
        Box::pin(async { Ok(()) })
    }

    fn invoke<'a>(
        &'a self,
        target: FunctionTarget,
        request: InvokeRequest,
    ) -> BoxFuture<'a, Result<InvocationOutcome, StubReason>> {
        Box::pin(async move {
            let event: Value = serde_json::from_slice(&request.payload).unwrap_or(Value::Null);
            self.calls
                .lock()
                .unwrap()
                .push((target.function_name.clone(), event.clone()));
            if event["refuse"] == true {
                return Err(StubReason::VmUnavailable);
            }
            Ok(match (self.handler)(target.function_name, event).await {
                Ok(value) => InvocationOutcome::success(Bytes::from(value.to_string()), Vec::new()),
                Err(value) => {
                    InvocationOutcome::unhandled(Bytes::from(value.to_string()), Vec::new())
                }
            })
        })
    }

    fn retire<'a>(&'a self, _: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}

struct Env {
    service: Arc<SfnService>,
    sfn: aws_sdk_sfn::Client,
    lambda: aws_sdk_lambda::Client,
    calls: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Env {
    /// An environment with the function `steps`, which does what `handler`
    /// does with the function's name and event.
    async fn new<F>(handler: impl Fn(String, Value) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<Value, Value>> + Send + 'static,
    {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let executor = Scripted {
            handler: Arc::new(move |name, event| Box::pin(handler(name, event))),
            calls: calls.clone(),
        };
        let services = DispatcherHandle::new();
        let service = Arc::new(SfnService::new().with_execution(services.clone()));
        let mock = MockAws::builder()
            .with_service(LambdaService::new().with_code_execution(Arc::new(executor)))
            .with_service(service.clone())
            .build();
        assert!(services.connect(mock.dispatcher()));
        let config = aws_config::defaults(BehaviorVersion::latest())
            .http_client(mock.http_client())
            .credentials_provider(mock.credentials_provider())
            .region(aws_config::Region::new(REGION))
            // `StartSyncExecution` answers when the execution ends.  On a
            // slow machine the SDK takes that silence for a dead connection.
            .stalled_stream_protection(StalledStreamProtectionConfig::disabled())
            .load()
            .await;
        let env = Self {
            service,
            sfn: aws_sdk_sfn::Client::new(&config),
            lambda: aws_sdk_lambda::Client::new(&config),
            calls,
        };
        env.create_function("steps").await;
        env
    }

    /// An environment whose function returns its event.
    async fn echo() -> Self {
        Self::new(|_, event| async { Ok(event) }).await
    }

    async fn create_function(&self, name: &str) {
        self.lambda
            .create_function()
            .function_name(name)
            .runtime(Runtime::Nodejs22x)
            .handler("index.handler")
            .role(ROLE)
            .code(FunctionCode::builder().zip_file(Blob::new("zip")).build())
            .send()
            .await
            .unwrap();
    }

    async fn create(&self, name: &str, definition: &Value) -> String {
        self.create_typed(name, definition, StateMachineType::Standard)
            .await
    }

    async fn create_typed(&self, name: &str, definition: &Value, kind: StateMachineType) -> String {
        self.sfn
            .create_state_machine()
            .name(name)
            .definition(definition.to_string())
            .role_arn(ROLE)
            .r#type(kind)
            .send()
            .await
            .unwrap()
            .state_machine_arn
    }

    async fn start(&self, state_machine: &str, name: &str, input: Value) -> String {
        self.sfn
            .start_execution()
            .state_machine_arn(state_machine)
            .name(name)
            .input(input.to_string())
            .send()
            .await
            .unwrap()
            .execution_arn
    }

    async fn describe(&self, execution: &str) -> DescribeExecutionOutput {
        self.sfn
            .describe_execution()
            .execution_arn(execution)
            .send()
            .await
            .unwrap()
    }

    async fn finished(&self, execution: &str) -> DescribeExecutionOutput {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let described = self.describe(execution).await;
            if described.status != ExecutionStatus::Running {
                return described;
            }
            assert!(Instant::now() < deadline, "{execution} is still running");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Run a new state machine to its end.
    async fn run(&self, definition: Value, input: Value) -> DescribeExecutionOutput {
        let state_machine = self.create("machine", &definition).await;
        let execution = self.start(&state_machine, "run", input).await;
        self.finished(&execution).await
    }

    async fn history(&self, execution: &str) -> Vec<HistoryEvent> {
        self.sfn
            .get_execution_history()
            .execution_arn(execution)
            .max_results(1000)
            .send()
            .await
            .unwrap()
            .events
    }

    /// Wait for the `count`th task token given to a function.
    async fn token(&self, count: usize) -> String {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let token = self
                .calls
                .lock()
                .unwrap()
                .iter()
                .filter_map(|(_, event)| event["taskToken"].as_str().map(String::from))
                .nth(count);
            if let Some(token) = token {
                return token;
            }
            assert!(Instant::now() < deadline, "no task token was given");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
}

fn output(execution: &DescribeExecutionOutput) -> Value {
    assert_eq!(
        execution.status,
        ExecutionStatus::Succeeded,
        "{:?}: {:?}",
        execution.error,
        execution.cause
    );
    serde_json::from_str(execution.output.as_deref().unwrap()).unwrap()
}

fn failure(execution: &DescribeExecutionOutput) -> (&str, &str) {
    assert_eq!(execution.status, ExecutionStatus::Failed);
    assert_eq!(execution.output, None);
    (
        execution.error.as_deref().unwrap_or(""),
        execution.cause.as_deref().unwrap_or(""),
    )
}

fn types(history: &[HistoryEvent]) -> Vec<&str> {
    history.iter().map(|e| e.r#type.as_str()).collect()
}

/// A JSONata machine of the given states, which starts at `A`.
fn jsonata(states: Value) -> Value {
    json!({"QueryLanguage": "JSONata", "StartAt": "A", "States": states})
}

/// A JSONPath machine of the given states, which starts at `A`.
fn jsonpath(states: Value) -> Value {
    json!({"StartAt": "A", "States": states})
}

fn invoke(payload: Value) -> Value {
    json!({"Type": "Task", "Resource": "arn:aws:states:::lambda:invoke", "End": true,
        "Arguments": {"FunctionName": FUNCTION, "Payload": payload},
        "Output": "{% $states.result.Payload %}"})
}

/// A Task that waits for its token, with the given further fields.
fn callback(fields: Value) -> Value {
    let mut task = json!({"Type": "Task", "End": true,
        "Resource": "arn:aws:states:::lambda:invoke.waitForTaskToken",
        "Arguments": {"FunctionName": FUNCTION,
            "Payload": {"taskToken": "{% $states.context.Task.Token %}"}}});
    let fields = fields.as_object().unwrap().clone();
    task.as_object_mut().unwrap().extend(fields);
    task
}

// ---------------------------------------------------------------------------
// The workflow of issue #97
// ---------------------------------------------------------------------------

/// The definition of issue #97 with its functions renamed and its long waits
/// shortened.
fn issue_97() -> Value {
    let mut definition: Value =
        serde_json::from_str(include_str!("fixtures/issue_97.asl.json")).unwrap();
    fn shorten(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                if fields.get("Type") == Some(&json!("Wait")) {
                    fields.insert("Seconds".into(), json!(1));
                }
                if fields.contains_key("IntervalSeconds") {
                    fields.insert("IntervalSeconds".into(), json!(1));
                    fields.insert("MaxAttempts".into(), json!(1));
                }
                fields.values_mut().for_each(shorten);
            }
            Value::Array(items) => items.iter_mut().for_each(shorten),
            _ => {}
        }
    }
    shorten(&mut definition);
    definition
}

/// The steps function: a small model of the orchestrator behind issue #97.
/// `script` says what `gate` answers, by how often it was asked.
async fn issue_97_env(runner: Duration, script: fn(usize, &Value) -> Value) -> Env {
    let gates = Arc::new(Mutex::new(0));
    let env = Env::new(move |function, event| {
        let gates = gates.clone();
        async move {
            if function == "seifert-example-runner" {
                tokio::time::sleep(runner).await;
                return Ok(json!({"ran": event["runId"]}));
            }
            let mut state = event["state"].clone();
            let next = match event["step"].as_str().unwrap() {
                "prepare" => {
                    state["run"] = json!({"executor": "small", "jobId": state["jobId"],
                        "stack": "s", "planId": "p", "phase": "plan", "runId": "r-1",
                        "timeoutSeconds": 5});
                    "lease"
                }
                "waitForLease" if state["waited"] != true => {
                    state["waited"] = json!(true);
                    "leaseWait"
                }
                "waitForLease" => "beforeRun",
                "beforeRun" => "run",
                "finalize"
                    if state["failure"]["error"] == "Seifert.RunnerStopped"
                        && state.get("gate").is_none() =>
                {
                    state["gate"] = json!({"timeoutSeconds": 1});
                    "gate"
                }
                "finalize" => {
                    state["after"] = json!("done");
                    "notify"
                }
                "gate" => {
                    let count = {
                        let mut gates = gates.lock().unwrap();
                        *gates += 1;
                        *gates - 1
                    };
                    return Ok(script(count, &state));
                }
                "notify" => "done",
                _ => return Ok(Value::Null),
            };
            state["next"] = json!(next);
            Ok(state)
        }
    })
    .await;
    env.create_function("seifert-example-steps").await;
    env.create_function("seifert-example-runner").await;
    env
}

fn with_next(state: &Value, next: &str) -> Value {
    let mut state = state.clone();
    state["next"] = json!(next);
    state
}

#[tokio::test]
async fn issue_97_runs_from_plan_through_the_gate_to_the_end() {
    // The gate waits for approval, times out, asks for a review, waits again
    // and is approved.
    let env = issue_97_env(Duration::from_millis(1200), |count, state| match count {
        0 => with_next(state, "gateWait"),
        1 => {
            let mut state = with_next(state, "review");
            state["review"] = json!({"by": "r"});
            state
        }
        2 => {
            assert_eq!(state.get("review"), None);
            let mut state = with_next(state, "gateWait");
            state["gate"]["timeoutSeconds"] = json!(20);
            state
        }
        _ => with_next(state, "finalize"),
    })
    .await;
    let machine = env.create("seifert", &issue_97()).await;
    let execution = env.start(&machine, "job-1", json!({"jobId": "j1"})).await;
    assert_eq!(
        execution,
        "arn:aws:states:ap-northeast-1:123456789012:execution:seifert:job-1"
    );

    let (first, second) = (env.token(0).await, env.token(1).await);
    assert_ne!(first, second);
    let late = env
        .sfn
        .send_task_success()
        .task_token(first)
        .output("{}")
        .send()
        .await
        .unwrap_err();
    assert!(late.into_service_error().is_task_timed_out());
    env.sfn
        .send_task_success()
        .task_token(second)
        .output("{}")
        .send()
        .await
        .unwrap();

    let done = env.finished(&execution).await;
    let state = output(&done);
    assert_eq!(state["next"], "done");
    // The runner's Fail state reached the Parallel's Catch by name.
    assert_eq!(state["failure"]["error"], "Seifert.RunnerStopped");

    let calls = env.calls.lock().unwrap().clone();
    let steps: Vec<_> = calls
        .iter()
        .filter_map(|(_, event)| event["step"].as_str())
        .collect();
    assert!(steps.contains(&"watch"), "{steps:?}");
    assert!(steps.contains(&"review"), "{steps:?}");
    let runner = calls
        .iter()
        .find(|(name, _)| name == "seifert-example-runner");
    assert_eq!(runner.unwrap().1["runId"], "r-1");
}

#[tokio::test]
async fn issue_97_cancels_at_the_gate_and_times_the_runner_out() {
    let env = issue_97_env(Duration::ZERO, |_, state| {
        let mut state = with_next(state, "gateWait");
        state["gate"]["timeoutSeconds"] = json!(20);
        state
    })
    .await;
    let machine = env.create("seifert", &issue_97()).await;
    let execution = env.start(&machine, "job", json!({"jobId": "j"})).await;
    env.sfn
        .send_task_failure()
        .task_token(env.token(0).await)
        .error("Seifert.Cancelled")
        .cause("by request")
        .send()
        .await
        .unwrap();
    let state = output(&env.finished(&execution).await);
    assert_eq!(
        state["failure"],
        json!({"error": "Seifert.Cancelled", "cause": "by request"})
    );

    let slow = issue_97_env(Duration::from_secs(60), |_, _| unreachable!()).await;
    let state = output(&slow.run(issue_97(), json!({"jobId": "j"})).await);
    assert_eq!(state["failure"]["error"], "Seifert.RunTimedOut");
}

#[tokio::test]
async fn issue_97_reports_the_unsupported_ecs_executor() {
    let env = Env::echo().await;
    let mut definition = issue_97();
    definition["StartAt"] = json!("Run_ecs");
    definition["States"]["Finalize"] = json!({"Type": "Succeed"});
    let run = json!({"jobId": "j", "stack": "s", "planId": "p", "phase": "plan", "runId": "r",
        "timeoutSeconds": 5});
    let failure = output(&env.run(definition, json!({"run": run})).await)["failure"].clone();
    assert_eq!(failure["error"], "Seifert.RunFailed");
    // The Catch passes the Error Name on as the cause.
    assert_eq!(failure["cause"], "States.TaskFailed");
}

// ---------------------------------------------------------------------------
// Tasks
// ---------------------------------------------------------------------------

#[tokio::test]
async fn invoke_gives_the_sdk_result_and_a_function_arn_only_the_payload() {
    let env = Env::echo().await;
    let mut task = invoke(json!({"n": 1}));
    task["Output"] = json!("{% $states.result %}");
    let result = output(&env.run(jsonata(json!({"A": task})), json!({})).await);
    assert_eq!(result["StatusCode"], 200);
    assert_eq!(result["Payload"], json!({"n": 1}));
    assert_eq!(result["ExecutedVersion"], "$LATEST");
    assert_eq!(result["SdkHttpMetadata"]["HttpStatusCode"], 200);
    assert!(result["SdkResponseMetadata"]["RequestId"].is_string());

    let direct = jsonpath(
        json!({"A": {"Type": "Task", "Resource": format!("{FUNCTION}:$LATEST"),
        "ResultPath": "$.result", "End": true}}),
    );
    let machine = env.create("direct", &direct).await;
    let execution = env.start(&machine, "x", json!({"n": 2})).await;
    assert_eq!(
        output(&env.finished(&execution).await),
        json!({"n": 2, "result": {"n": 2}})
    );
    assert_eq!(
        types(&env.history(&execution).await),
        [
            "ExecutionStarted",
            "TaskStateEntered",
            "LambdaFunctionScheduled",
            "LambdaFunctionStarted",
            "LambdaFunctionSucceeded",
            "TaskStateExited",
            "ExecutionSucceeded",
        ]
    );
}

#[tokio::test]
async fn an_event_invocation_does_not_wait() {
    let env = Env::new(|_, _| async {
        tokio::time::sleep(Duration::from_secs(60)).await;
        Ok(Value::Null)
    })
    .await;
    let mut task = invoke(json!({}));
    task["Arguments"]["InvocationType"] = json!("Event");
    task["Output"] = json!("{% $states.result.StatusCode %}");
    let started = Instant::now();
    let done = env.run(jsonata(json!({"A": task})), json!({})).await;
    assert_eq!(output(&done), 202);
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[tokio::test]
async fn function_errors_carry_their_type_and_payload() {
    let error = json!({"errorType": "OutOfCheese", "errorMessage": "redo"});
    let env = Env::new({
        let error = error.clone();
        move |_, _| {
            let error = error.clone();
            async move { Err(error) }
        }
    })
    .await;
    let done = env
        .run(jsonata(json!({"A": invoke(json!({}))})), json!({}))
        .await;
    let (name, cause) = failure(&done);
    assert_eq!(name, "OutOfCheese");
    assert_eq!(serde_json::from_str::<Value>(cause).unwrap(), error);
}

#[tokio::test]
async fn failures_to_invoke_are_errors_of_the_task() {
    let env = Env::echo().await;
    let mut missing = invoke(json!({}));
    missing["Arguments"]["FunctionName"] = json!("nowhere");
    for (index, (task, error, cause)) in [
        (
            missing,
            "Lambda.ResourceNotFoundException",
            "Function not found",
        ),
        (
            invoke(json!({"refuse": true})),
            "States.TaskFailed",
            "vm-unavailable",
        ),
        (
            json!({"Type": "Task", "Resource": "arn:aws:states:::sqs:sendMessage", "End": true}),
            "States.TaskFailed",
            "arn:aws:states:::sqs:sendMessage",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let machine = env
            .create(&format!("m{index}"), &jsonata(json!({"A": task})))
            .await;
        let done = env
            .finished(&env.start(&machine, "x", json!({})).await)
            .await;
        let (actual, text) = failure(&done);
        assert_eq!(actual, error);
        assert!(text.contains(cause), "{text}");
    }
}

#[tokio::test]
async fn failed_tasks_are_retried() {
    let count = Arc::new(Mutex::new(0));
    let env = Env::new(move |_, event| {
        let count = count.clone();
        async move {
            let mut count = count.lock().unwrap();
            *count += 1;
            if *count < 3 {
                Err(json!({"errorType": "Flaky"}))
            } else {
                Ok(event)
            }
        }
    })
    .await;
    let mut task = invoke(json!({"retries": "{% $states.context.State.RetryCount %}"}));
    task["Retry"] = json!([{"ErrorEquals": ["Flaky"], "IntervalSeconds": 1, "BackoffRate": 1.0}]);
    let started = Instant::now();
    let done = env.run(jsonata(json!({"A": task})), json!({})).await;
    assert_eq!(output(&done), json!({"retries": 2}));
    assert!(started.elapsed() >= Duration::from_secs(2));
}

#[tokio::test]
async fn a_timeout_is_caught_by_name_before_the_wildcard() {
    let env = Env::new(|_, _| async {
        tokio::time::sleep(Duration::from_secs(60)).await;
        Ok(Value::Null)
    })
    .await;
    let mut task = invoke(json!({}));
    task["TimeoutSeconds"] = json!("{% $states.input.limit %}");
    task["Catch"] = json!([
        {"ErrorEquals": ["States.TaskFailed"], "Next": "Wrong"},
        {"ErrorEquals": ["States.Timeout"], "Next": "Right"},
        {"ErrorEquals": ["States.ALL"], "Next": "Wrong"},
    ]);
    let states = json!({"A": task, "Right": {"Type": "Succeed"}, "Wrong": {"Type": "Fail"}});
    let done = env.run(jsonata(states), json!({"limit": 1})).await;
    assert_eq!(output(&done)["Error"], "States.Timeout");
    let history = env.history(&done.execution_arn).await;
    assert!(types(&history).contains(&"TaskTimedOut"));
}

// ---------------------------------------------------------------------------
// Task tokens
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_callback_may_come_before_the_invocation_returns() {
    // The function answers through the token, then keeps running.
    let client: Arc<Mutex<Option<aws_sdk_sfn::Client>>> = Arc::default();
    let env = Env::new({
        let client = client.clone();
        move |_, event| {
            let client = client.lock().unwrap().clone().unwrap();
            async move {
                client
                    .send_task_success()
                    .task_token(event["taskToken"].as_str().unwrap())
                    .output("{\"approved\": true}")
                    .send()
                    .await
                    .unwrap();
                tokio::time::sleep(Duration::from_secs(60)).await;
                Ok(Value::Null)
            }
        }
    })
    .await;
    *client.lock().unwrap() = Some(env.sfn.clone());
    let done = env
        .run(jsonata(json!({"A": callback(json!({}))})), json!({}))
        .await;
    assert_eq!(output(&done), json!({"approved": true}));
}

#[tokio::test]
async fn tokens_are_closed_when_their_task_is_over() {
    let env = Env::echo().await;
    let machine = env
        .create("m", &jsonata(json!({"A": callback(json!({}))})))
        .await;
    let execution = env.start(&machine, "x", json!({})).await;
    let token = env.token(0).await;
    let send = |token: &str, output: &str| {
        env.sfn
            .send_task_success()
            .task_token(token)
            .output(output)
            .send()
    };

    let unknown = send("unknown", "{}").await.unwrap_err();
    assert!(unknown.into_service_error().is_task_does_not_exist());
    let invalid = send(&token, "{").await.unwrap_err();
    assert!(invalid.into_service_error().is_invalid_output());
    send(&token, "7").await.unwrap();
    let again = send(&token, "8").await.unwrap_err();
    assert!(again.into_service_error().is_task_timed_out());
    assert_eq!(output(&env.finished(&execution).await), 7);

    // Stopping the execution closes the token at once.
    let execution = env.start(&machine, "y", json!({})).await;
    let token = env.token(1).await;
    env.sfn
        .stop_execution()
        .execution_arn(execution)
        .send()
        .await
        .unwrap();
    let stopped = send(&token, "{}").await.unwrap_err();
    assert!(stopped.into_service_error().is_task_timed_out());
}

#[tokio::test]
async fn heartbeats_keep_a_waiting_task_alive() {
    let env = Env::echo().await;
    let task = callback(json!({"HeartbeatSeconds": 1, "Catch": [
        {"ErrorEquals": ["States.Timeout"], "Next": "B"}]}));
    let machine = env
        .create("m", &jsonata(json!({"A": task, "B": {"Type": "Succeed"}})))
        .await;
    let started = Instant::now();
    let execution = env.start(&machine, "x", json!({})).await;
    let token = env.token(0).await;
    for _ in 0..3 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        env.sfn
            .send_task_heartbeat()
            .task_token(&token)
            .send()
            .await
            .unwrap();
    }
    let done = env.finished(&execution).await;
    assert!(started.elapsed() >= Duration::from_millis(2400));
    assert_eq!(output(&done)["Error"], "States.HeartbeatTimeout");
}

// ---------------------------------------------------------------------------
// Parallel, Map and variables
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_failing_branch_ends_its_siblings_and_keeps_its_error() {
    let env = Env::echo().await;
    let endless = json!({"StartAt": "W", "States": {
        "W": {"Type": "Wait", "Seconds": 0, "Next": "V"},
        "V": {"Type": "Wait", "Seconds": 1, "Next": "W"}}});
    let failing = json!({"StartAt": "F", "States": {
        "F": {"Type": "Fail", "Error": "Mine", "Cause": "because"}}});
    let done = env
        .run(
            jsonata(json!({
                "A": {"Type": "Parallel", "Branches": [endless, failing], "Next": "B",
                    "Catch": [{"ErrorEquals": ["Mine"], "Next": "B"}]},
                "B": {"Type": "Wait", "Seconds": 2, "End": true},
            })),
            json!({}),
        )
        .await;
    assert_eq!(output(&done), json!({"Error": "Mine", "Cause": "because"}));
    // Nothing of the sibling after the Parallel failed.
    let history = env.history(&done.execution_arn).await;
    let types = types(&history);
    let failed = types.iter().position(|t| *t == "ParallelStateFailed");
    assert_eq!(
        types[failed.unwrap() + 1..],
        [
            "ParallelStateExited",
            "WaitStateEntered",
            "WaitStateExited",
            "ExecutionSucceeded"
        ]
    );
}

#[tokio::test]
async fn branches_give_an_array_and_have_their_own_variables() {
    let env = Env::echo().await;
    let branch = |value: Value| {
        json!({"StartAt": "X", "States": {
            "X": {"Type": "Pass", "Assign": {"v": value}, "Next": "Y"},
            "Y": {"Type": "Pass", "Output": "{% $v & $outer %}", "End": true}}})
    };
    let done = env
        .run(
            jsonata(json!({
                "A": {"Type": "Pass", "Assign": {"v": "v", "outer": "!"}, "Next": "P"},
                "P": {"Type": "Parallel", "Branches": [branch(json!("a")), branch(json!("b"))],
                    "Assign": {"all": "{% $states.result %}"}, "Next": "Z"},
                "Z": {"Type": "Pass", "Output": "{% {'all': $all, 'v': $v} %}", "End": true},
            })),
            json!({}),
        )
        .await;
    assert_eq!(output(&done), json!({"all": ["a!", "b!"], "v": "v"}));
}

#[tokio::test]
async fn a_jsonpath_workflow_with_a_map() {
    let running = Arc::new(Mutex::new((0, 0)));
    let env = Env::new({
        let running = running.clone();
        move |_, event| {
            let running = running.clone();
            async move {
                {
                    let mut running = running.lock().unwrap();
                    running.0 += 1;
                    running.1 = running.1.max(running.0);
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
                running.lock().unwrap().0 -= 1;
                Ok(json!(event["n"].as_i64().unwrap() * 10))
            }
        }
    })
    .await;
    let done = env
        .run(
            jsonpath(json!({
                "A": {"Type": "Map", "ItemsPath": "$.items", "MaxConcurrency": 2,
                    "ItemSelector": {"n.$": "$$.Map.Item.Value", "i.$": "$$.Map.Item.Index",
                        "by.$": "$.by"},
                    "ItemProcessor": {"StartAt": "T", "States": {
                        "T": {"Type": "Task", "Resource": FUNCTION, "ResultPath": "$.out",
                            "End": true}}},
                    "ResultPath": "$.results", "Next": "C"},
                "C": {"Type": "Choice", "Default": "Bad", "Choices": [
                    {"Variable": "$.results[2].out", "NumericEquals": 30, "Next": "B"}]},
                "B": {"Type": "Pass", "End": true, "Parameters": {
                    "text.$": "States.Format('{} has {}', $.by, States.ArrayLength($.results))",
                    "outs.$": "$.results[*].out"}},
                "Bad": {"Type": "Fail"},
            })),
            json!({"items": [1, 2, 3], "by": "me"}),
        )
        .await;
    assert_eq!(
        output(&done),
        json!({"text": "me has 3", "outs": [10, 20, 30]})
    );
    assert_eq!(running.lock().unwrap().1, 2);
}

// ---------------------------------------------------------------------------
// The execution API
// ---------------------------------------------------------------------------

#[tokio::test]
async fn names_can_be_reused_only_for_the_same_running_execution() {
    let env = Env::echo().await;
    let machine = env
        .create("m", &jsonata(json!({"A": callback(json!({}))})))
        .await;
    let start = |input: &str| {
        env.sfn
            .start_execution()
            .state_machine_arn(&machine)
            .name("x")
            .input(input)
            .send()
    };
    let first = start("{}").await.unwrap().execution_arn;
    assert_eq!(start("{}").await.unwrap().execution_arn, first);
    let other = start("[]").await.unwrap_err().into_service_error();
    assert!(other.is_execution_already_exists());
    let token = env.token(0).await;
    env.sfn
        .send_task_success()
        .task_token(token)
        .output("1")
        .send()
        .await
        .unwrap();
    env.finished(&first).await;
    let closed = start("{}").await.unwrap_err().into_service_error();
    assert!(closed.is_execution_already_exists());
    let invalid = start("{").await.unwrap_err().into_service_error();
    assert!(invalid.is_invalid_execution_input());
    // Started once only.
    assert_eq!(env.calls.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn stopping_keeps_the_error_and_the_first_end_wins() {
    let env = Env::echo().await;
    let machine = env
        .create(
            "m",
            &jsonata(json!({"A": {"Type": "Wait", "Seconds": 600, "End": true}})),
        )
        .await;
    let execution = env.start(&machine, "x", json!({})).await;
    let stop = |error: &str| {
        env.sfn
            .stop_execution()
            .execution_arn(&execution)
            .error(error)
            .cause("why")
            .send()
    };
    stop("First").await.unwrap();
    stop("Second").await.unwrap();
    let done = env.describe(&execution).await;
    assert_eq!(done.status, ExecutionStatus::Aborted);
    assert_eq!(done.error.as_deref(), Some("First"));
    assert_eq!(done.cause.as_deref(), Some("why"));
    let history = env.history(&execution).await;
    let last = history.last().unwrap();
    assert_eq!(last.r#type, HistoryEventType::ExecutionAborted);
    let details = last.execution_aborted_event_details.as_ref().unwrap();
    assert_eq!(details.error.as_deref(), Some("First"));

    let redriven = env
        .sfn
        .redrive_execution()
        .execution_arn(&execution)
        .send()
        .await;
    assert!(
        redriven
            .unwrap_err()
            .into_service_error()
            .is_execution_not_redrivable()
    );
}

/// `winterbaume-server` is reached at a local address, which names no region.
#[tokio::test]
async fn the_region_of_a_request_to_a_local_address_is_the_signed_one() {
    use winterbaume_core::{MockRequest, MockService};
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-amz-target",
        "AWSStepFunctions.CreateStateMachine".parse().unwrap(),
    );
    headers.insert(
        http::header::AUTHORIZATION,
        "AWS4-HMAC-SHA256 Credential=AKID/20261227/ap-northeast-1/states/aws4_request, \
         SignedHeaders=host, Signature=x"
            .parse()
            .unwrap(),
    );
    let response = SfnService::new()
        .handle(MockRequest {
            method: "POST".to_string(),
            uri: "http://localhost:5555/".to_string(),
            headers,
            body: json!({"name": "m", "roleArn": ROLE, "definition": "{}"})
                .to_string()
                .into(),
        })
        .await;
    let body: Value = serde_json::from_slice(&response.body).unwrap();
    assert_eq!(
        body["stateMachineArn"],
        "arn:aws:states:ap-northeast-1:123456789012:stateMachine:m"
    );
}

#[tokio::test]
async fn executions_are_listed_by_status() {
    let env = Env::echo().await;
    let choice = json!({"Type": "Choice", "Default": "W", "Choices": [
        {"Condition": "{% $states.input = 1 %}", "Next": "S"}]});
    let machine = env
        .create(
            "m",
            &jsonata(json!({"A": choice, "S": {"Type": "Succeed"},
                "W": {"Type": "Wait", "Seconds": 600, "End": true}})),
        )
        .await;
    let done = env.start(&machine, "done", json!(1)).await;
    env.start(&machine, "waiting", json!(2)).await;
    env.finished(&done).await;
    for (status, name) in [
        (ExecutionStatus::Succeeded, "done"),
        (ExecutionStatus::Running, "waiting"),
    ] {
        let listed = env
            .sfn
            .list_executions()
            .state_machine_arn(&machine)
            .status_filter(status)
            .send()
            .await
            .unwrap()
            .executions;
        let names: Vec<_> = listed.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, [name]);
    }
}

#[tokio::test]
async fn the_machines_own_timeout_ends_the_execution() {
    let env = Env::echo().await;
    let mut definition = jsonata(json!({"A": {"Type": "Wait", "Seconds": 600, "End": true}}));
    definition["TimeoutSeconds"] = json!(1);
    let done = env.run(definition, json!({})).await;
    assert_eq!(done.status, ExecutionStatus::TimedOut);
    let history = env.history(&done.execution_arn).await;
    assert_eq!(*types(&history).last().unwrap(), "ExecutionTimedOut");
}

#[tokio::test]
async fn an_execution_keeps_the_definition_it_started_with() {
    let env = Env::echo().await;
    let definition = |text: &str| {
        jsonata(json!({
            "A": {"Type": "Wait", "Seconds": 1, "Next": "B"},
            "B": {"Type": "Pass", "Output": text, "End": true}}))
    };
    let machine = env.create("m", &definition("old")).await;
    let execution = env.start(&machine, "x", json!({})).await;
    env.sfn
        .update_state_machine()
        .state_machine_arn(&machine)
        .definition(definition("new").to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(output(&env.finished(&execution).await), "old");
}

#[tokio::test]
async fn history_is_paged_reversed_and_stripped() {
    let env = Env::echo().await;
    let done = env
        .run(
            jsonata(json!({
                "A": {"Type": "Pass", "Assign": {"x": 1}, "Next": "B"},
                "B": {"Type": "Succeed"}})),
            json!({"secret": 1}),
        )
        .await;
    let history = env.history(&done.execution_arn).await;
    assert_eq!(
        types(&history),
        [
            "ExecutionStarted",
            "PassStateEntered",
            "PassStateExited",
            "SucceedStateEntered",
            "SucceedStateExited",
            "ExecutionSucceeded"
        ]
    );
    let ids: Vec<_> = history
        .iter()
        .map(|e| (e.id, e.previous_event_id))
        .collect();
    assert_eq!(ids, [(1, 0), (2, 1), (3, 2), (4, 3), (5, 4), (6, 5)]);
    let started = history[0].execution_started_event_details.as_ref().unwrap();
    assert_eq!(started.input.as_deref(), Some("{\"secret\":1}"));
    assert_eq!(started.role_arn.as_deref(), Some(ROLE));
    let exited = history[2].state_exited_event_details.as_ref().unwrap();
    assert_eq!(exited.name, "A");
    assert_eq!(
        exited.assigned_variables,
        Some(HashMap::from([("x".to_string(), "1".to_string())]))
    );

    let page = |token: Option<String>| {
        env.sfn
            .get_execution_history()
            .execution_arn(&done.execution_arn)
            .reverse_order(true)
            .include_execution_data(false)
            .max_results(4)
            .set_next_token(token)
            .send()
    };
    let first = page(None).await.unwrap();
    let second = page(first.next_token.clone()).await.unwrap();
    assert_eq!(second.next_token, None);
    let events: Vec<_> = first.events.into_iter().chain(second.events).collect();
    let ids: Vec<_> = events.iter().map(|e| e.id).collect();
    assert_eq!(ids, [6, 5, 4, 3, 2, 1]);
    let started = events[5].execution_started_event_details.as_ref().unwrap();
    assert_eq!(started.input, None);
    let wrong = page(Some("nonsense".into())).await.unwrap_err();
    assert!(wrong.into_service_error().is_invalid_token());
}

#[tokio::test]
async fn evaluation_errors_and_bad_definitions_fail_the_execution() {
    let env = Env::echo().await;
    let done = env
        .run(
            jsonata(
                json!({"A": {"Type": "Pass", "Output": "{% $states.input.gone %}",
                "End": true}}),
            ),
            json!({}),
        )
        .await;
    assert_eq!(failure(&done).0, "States.QueryEvaluationError");
    let history = env.history(&done.execution_arn).await;
    let failed = history
        .iter()
        .find(|e| e.r#type == HistoryEventType::EvaluationFailed);
    let details = failed.unwrap().evaluation_failed_event_details.clone();
    assert_eq!(details.unwrap().state, "A");

    let bad = env
        .create(
            "bad",
            &jsonata(json!({"A": {"Type": "Pass", "Next": "Nowhere"}})),
        )
        .await;
    let done = env.finished(&env.start(&bad, "x", json!({})).await).await;
    let (error, cause) = failure(&done);
    assert_eq!(error, "States.Runtime");
    assert!(cause.contains("Nowhere"), "{cause}");
}

#[tokio::test]
async fn an_endless_definition_stops_at_the_history_limit() {
    let env = Env::echo().await;
    let done = env
        .run(
            jsonpath(
                json!({"A": {"Type": "Pass", "Next": "B"}, "B": {"Type": "Pass", "Next": "A"}}),
            ),
            json!({}),
        )
        .await;
    assert!(failure(&done).1.contains("25000"));
    let last = env
        .sfn
        .get_execution_history()
        .execution_arn(&done.execution_arn)
        .reverse_order(true)
        .max_results(1)
        .send()
        .await
        .unwrap();
    assert_eq!(last.events[0].id, 25_000);
}

/// The quota of 25,000 history events is one of Standard workflows.
#[tokio::test]
async fn express_executions_have_no_history_limit() {
    let env = Env::echo().await;
    let definition = jsonpath(json!({"A": {"Type": "Map", "End": true, "ItemProcessor": {
    "StartAt": "P", "States": {
        "P": {"Type": "Pass", "Next": "Q"},
        "Q": {"Type": "Pass", "End": true},
    }}}}));
    let machine = env
        .create_typed("e", &definition, StateMachineType::Express)
        .await;
    let input = json!(vec![1; 7_000]).to_string();
    let done = env
        .sfn
        .start_sync_execution()
        .state_machine_arn(machine)
        .input(&input)
        .send()
        .await
        .unwrap();
    assert_eq!(done.status.as_str(), "SUCCEEDED", "{:?}", done.cause);
    assert_eq!(done.output, Some(input));
}

/// An execution started before the state is replaced must not go on in one
/// of the same name that is started afterwards.
#[tokio::test]
async fn replacing_the_state_gives_its_executions_up() {
    let env = Env::echo().await;
    let machine = env
        .create(
            "m",
            &jsonata(json!({
                "A": {"Type": "Wait", "Seconds": 1, "Next": "B"},
                "B": callback(json!({})),
            })),
        )
        .await;
    let account = "123456789012";
    let baseline = env.service.snapshot(account, REGION).await;
    for merge in [false, true] {
        env.calls.lock().unwrap().clear();
        env.start(&machine, "x", json!({"old": true})).await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        let view = baseline.clone();
        if merge {
            env.service.merge(account, REGION, view).await.unwrap();
        } else {
            env.service.restore(account, REGION, view).await.unwrap();
        }
        let execution = env.start(&machine, "x", json!({"new": true})).await;
        // The old one would have invoked the function first.
        let token = env.token(0).await;
        env.sfn
            .send_task_success()
            .task_token(token)
            .output("{}")
            .send()
            .await
            .unwrap();
        output(&env.finished(&execution).await);
        let history = types(&env.history(&execution).await).join(" ");
        assert_eq!(history.matches("ExecutionStarted").count(), 1);
        assert_eq!(history.matches("WaitStateExited").count(), 1, "{history}");
        assert_eq!(env.calls.lock().unwrap().len(), 1, "merge: {merge}");

        // A token of an execution that is given up is closed.
        let waiting = env.start(&machine, "y", json!({})).await;
        let token = env.token(1).await;
        env.service
            .restore(account, REGION, baseline.clone())
            .await
            .unwrap();
        let late = env.sfn.send_task_heartbeat().task_token(token).send().await;
        assert!(
            late.unwrap_err().into_service_error().is_task_timed_out(),
            "{waiting}"
        );
    }
}

#[tokio::test]
async fn deleting_a_state_machine_ends_its_executions() {
    let env = Env::echo().await;
    let machine = env
        .create("m", &jsonata(json!({"A": callback(json!({}))})))
        .await;
    env.start(&machine, "x", json!({})).await;
    let token = env.token(0).await;
    env.sfn
        .delete_state_machine()
        .state_machine_arn(&machine)
        .send()
        .await
        .unwrap();
    let error = env
        .sfn
        .send_task_heartbeat()
        .task_token(token)
        .send()
        .await
        .unwrap_err();
    assert!(error.into_service_error().is_task_timed_out());
}

#[tokio::test]
async fn synchronous_executions_give_the_result() {
    let env = Env::echo().await;
    let definition = jsonata(json!({"A": invoke(json!("{% $states.input %}"))}));
    let express = env
        .create_typed("e", &definition, StateMachineType::Express)
        .await;
    let run = |machine: &str, input: &str| {
        env.sfn
            .start_sync_execution()
            .state_machine_arn(machine)
            .input(input)
            .send()
    };
    let done = run(&express, "{\"a\":1}").await.unwrap();
    assert_eq!(done.status.as_str(), "SUCCEEDED");
    assert_eq!(done.output.as_deref(), Some("{\"a\":1}"));
    let failed = run(&express, "{\"refuse\":true}").await.unwrap();
    assert_eq!(failed.status.as_str(), "FAILED");
    assert_eq!(failed.error.as_deref(), Some("States.TaskFailed"));
    assert_eq!(failed.output, None);

    let standard = env.create("s", &definition).await;
    let refused = run(&standard, "{}").await.unwrap_err();
    assert_eq!(
        refused.into_service_error().code(),
        Some("StateMachineTypeNotSupported")
    );
}
