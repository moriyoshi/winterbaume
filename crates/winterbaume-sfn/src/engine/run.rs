//! The interpreter of one execution.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, SecondsFormat, SubsecRound as _, Utc};
use futures_util::StreamExt as _;
use futures_util::stream::FuturesUnordered;
use serde_json::{Map, Value, json};
use tokio::time::Instant;
use winterbaume_sfn_asl_eval::definition::{Machine, StateDef, parse_definition};
use winterbaume_sfn_asl_eval::flow::{self, Completion};
use winterbaume_sfn_asl_eval::jsonpath::Scope;
use winterbaume_sfn_asl_eval::model::StateType;
use winterbaume_sfn_asl_eval::retry::{RetryCounts, matches_error};
use winterbaume_sfn_asl_eval::runtime_error::{
    HEARTBEAT_TIMEOUT, QUERY_EVALUATION_ERROR, StateError, TASK_FAILED, TIMEOUT,
};

use super::lambda::Invocation;
use super::tokens::{OpenToken, Signal};
use super::{Engine, State};
use crate::types::{EventDetails, Execution, ExecutionStatus, StateMachine};
use crate::views::StepfunctionsStateView;

/// The most history events of a Standard execution, the last included.
const MAX_EVENTS: i64 = 25_000;
/// How many iterations of an inline `Map` AWS runs at once.
const MAX_INLINE_CONCURRENCY: usize = 40;
/// How long an Express execution may take.
const MAX_EXPRESS_DURATION: Duration = Duration::from_secs(300);

type Fields = Map<String, Value>;

/// Why a state, a branch or the execution did not go on.
enum Stop {
    /// An error that retriers and catchers may handle.
    Failed(StateError),
    /// An error that ends the execution whatever the definition says.
    Fatal(StateError),
    /// The execution was closed by someone else.
    Closed,
}

impl From<StateError> for Stop {
    fn from(error: StateError) -> Self {
        Stop::Failed(error)
    }
}

pub(super) struct Run {
    engine: Arc<Engine>,
    state: State,
    account_id: String,
    region: String,
    execution_arn: String,
    role_arn: String,
    express: bool,
    definition: String,
    input: Value,
    /// The parts of the Context Object that stay the same.
    context: Value,
}

/// A state being run: what the Context Object says about it.
struct Visit<'a> {
    state: &'a StateDef,
    input: &'a Value,
    variables: &'a Fields,
    entered: String,
    retries: u64,
}

fn timestamp(at: DateTime<Utc>) -> String {
    at.trunc_subsecs(3)
        .to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

fn seconds(duration: Option<Duration>) -> Option<i64> {
    duration.map(|d| d.as_secs() as i64)
}

impl Run {
    pub fn new(
        engine: Arc<Engine>,
        state: State,
        machine: &StateMachine,
        execution: &Execution,
        input: Value,
        (account_id, region): (&str, &str),
    ) -> Self {
        Self {
            engine,
            state,
            account_id: account_id.to_string(),
            region: region.to_string(),
            execution_arn: execution.execution_arn.clone(),
            role_arn: machine.role_arn.clone(),
            express: machine.r#type == "EXPRESS",
            definition: machine.definition.clone(),
            context: json!({
                "Execution": {
                    "Id": execution.execution_arn,
                    "Input": input,
                    "Name": execution.name,
                    "RoleArn": machine.role_arn,
                    "StartTime": timestamp(execution.start_date),
                    "RedriveCount": 0,
                },
                "StateMachine": {"Id": machine.arn, "Name": machine.name},
            }),
            input,
        }
    }

    /// Run the execution to its end.
    pub async fn execute(self) {
        let mut previous = 0;
        let result = self.run(&mut previous).await;
        let (status, output, error) = match result {
            Ok(output) => (ExecutionStatus::Succeeded, Some(output.to_string()), None),
            Err(Ended::TimedOut) => (ExecutionStatus::TimedOut, None, None),
            Err(Ended::Stopped(Stop::Failed(error) | Stop::Fatal(error))) => {
                (ExecutionStatus::Failed, None, Some(error))
            }
            Err(Ended::Stopped(Stop::Closed)) => return,
        };
        let (error, cause) = error.map_or((None, None), |e| (e.error, e.cause));
        let view = {
            let mut state = self.state.write().await;
            if !self.engine.runs_here(&self.execution_arn) {
                return;
            }
            state.close_execution(&self.execution_arn, status, previous, output, error, cause);
            self.engine.running().remove(&self.execution_arn);
            StepfunctionsStateView::from(&*state)
        };
        self.engine
            .notifier
            .notify(&self.account_id, &self.region, &view);
    }

    async fn run(&self, previous: &mut i64) -> Result<Value, Ended> {
        let started = EventDetails {
            input: Some(self.input.to_string()),
            role_arn: Some(self.role_arn.clone()),
            ..Default::default()
        };
        self.record("ExecutionStarted", previous, started).await?;
        let machine = parse_definition(&self.definition)
            .map_err(|e| Stop::Fatal(StateError::runtime(format!("Invalid definition: {e}"))))?;
        let limit = machine.timeout_seconds.map(Duration::from_secs);
        let limit = if self.express {
            Some(limit.map_or(MAX_EXPRESS_DURATION, |l| l.min(MAX_EXPRESS_DURATION)))
        } else {
            limit
        };
        let work = self.machine(&machine, self.input.clone(), Fields::new(), previous);
        match limit {
            Some(limit) => tokio::time::timeout(limit, work)
                .await
                .map_err(|_| Ended::TimedOut)?
                .map_err(Ended::from),
            None => work.await.map_err(Ended::from),
        }
    }

    /// Append a history event after `previous`, which becomes its id.
    async fn record(
        &self,
        event_type: &str,
        previous: &mut i64,
        details: EventDetails,
    ) -> Result<(), Stop> {
        let mut state = self.state.write().await;
        if !self.engine.runs_here(&self.execution_arn) {
            return Err(Stop::Closed);
        }
        let count = state
            .execution_history
            .get(&self.execution_arn)
            .map_or(0, |events| events.len() as i64);
        // The last one is for the end of the execution.
        if count >= MAX_EVENTS - 1 {
            if self.express {
                // The quota is not for Express executions, whose history AWS
                // does not keep either.  Not recording more bounds memory.
                return Ok(());
            }
            return Err(Stop::Fatal(StateError::runtime(format!(
                "The execution reached the maximum number of history events ({MAX_EVENTS})."
            ))));
        }
        *previous = state
            .append_event(&self.execution_arn, event_type, *previous, details)
            .ok_or(Stop::Closed)?;
        Ok(())
    }

    /// Unwrap what evaluating an expression of a state gave, recording a
    /// failure.
    async fn evaluated<T>(
        &self,
        state: &StateDef,
        previous: &mut i64,
        result: Result<T, StateError>,
    ) -> Result<T, Stop> {
        match result {
            Err(error) if error.name() == QUERY_EVALUATION_ERROR => {
                let details = EventDetails {
                    name: Some(state.name.clone()),
                    error: error.error.clone(),
                    cause: error.cause.clone(),
                    ..Default::default()
                };
                self.record("EvaluationFailed", previous, details).await?;
                Err(error.into())
            }
            other => other.map_err(Stop::from),
        }
    }

    /// Run a state machine, a branch or an iteration to its end.
    ///
    /// `variables` are those of the enclosing scope: they can be read, and
    /// what is assigned here ends with the machine.
    fn machine<'a>(
        &'a self,
        machine: &'a Machine,
        mut input: Value,
        mut variables: Fields,
        previous: &'a mut i64,
    ) -> Pin<Box<dyn Future<Output = Result<Value, Stop>> + Send + 'a>> {
        Box::pin(async move {
            let mut current = &machine.start_at;
            loop {
                let state = machine.states.get(current).ok_or_else(|| {
                    Stop::Fatal(StateError::runtime(format!(
                        "There is no state '{current}'"
                    )))
                })?;
                let kind = state.kind;
                let entered = EventDetails {
                    name: Some(state.name.clone()),
                    input: Some(input.to_string()),
                    ..Default::default()
                };
                self.record(&format!("{kind:?}StateEntered"), previous, entered)
                    .await?;
                let mut visit = Visit {
                    state,
                    input: &input,
                    variables: &variables,
                    entered: timestamp(Utc::now()),
                    retries: 0,
                };
                let (next, completion) = self.state(&mut visit, previous).await?;
                let Completion { output, assigned } = completion;
                let size = flow::check_size(&output, "output of the state");
                self.evaluated(state, previous, size).await?;
                let exited = EventDetails {
                    name: Some(state.name.clone()),
                    output: Some(output.to_string()),
                    assigned_variables: (!assigned.is_empty()).then(|| {
                        assigned
                            .iter()
                            .map(|(name, value)| (name.clone(), value.to_string()))
                            .collect::<HashMap<_, _>>()
                    }),
                    ..Default::default()
                };
                self.record(&format!("{kind:?}StateExited"), previous, exited)
                    .await?;
                variables.extend(assigned);
                input = output;
                match next {
                    Some(next) => {
                        current = machine
                            .states
                            .get_key_value(&next)
                            .map(|(name, _)| name)
                            .ok_or_else(|| {
                                Stop::Fatal(StateError::runtime(format!(
                                    "There is no state '{next}'"
                                )))
                            })?;
                    }
                    None => return Ok(input),
                }
            }
        })
    }

    /// The Context Object as `visit` sees it.
    fn context(&self, visit: &Visit<'_>) -> Value {
        let mut context = self.context.clone();
        context["State"] = json!({
            "EnteredTime": visit.entered,
            "Name": visit.state.name,
            "RetryCount": visit.retries,
        });
        context
    }

    /// Run one state: where to go next, and with what.
    async fn state(
        &self,
        visit: &mut Visit<'_>,
        previous: &mut i64,
    ) -> Result<(Option<String>, Completion), Stop> {
        let state = visit.state;
        let next = state.next.clone();
        match state.kind {
            StateType::Task | StateType::Parallel | StateType::Map => {}
            kind => {
                let context = self.context(visit);
                let scope = visit.scope(&context);
                match kind {
                    StateType::Choice => {
                        let taken = flow::choose(state, &scope);
                        let taken = self.evaluated(state, previous, taken).await?;
                        return Ok((Some(taken.next), taken.completion));
                    }
                    StateType::Fail => {
                        let error = flow::fail(state, &scope);
                        return Err(self.evaluated(state, previous, error).await?.into());
                    }
                    StateType::Wait => {
                        let duration = flow::wait(state, &scope, Utc::now());
                        let duration = self.evaluated(state, previous, duration).await?;
                        tokio::time::sleep(duration).await;
                    }
                    _ => {}
                }
                let done = flow::complete_simple(state, &scope);
                return Ok((next, self.evaluated(state, previous, done).await?));
            }
        }

        let mut retries = RetryCounts::default();
        loop {
            let error = match self.attempt(visit, previous).await {
                Ok(completion) => return Ok((next, completion)),
                Err(Stop::Failed(error)) => error,
                Err(stop) => return Err(stop),
            };
            let random = || winterbaume_sfn_asl_eval::random(None);
            if let Some(delay) = retries.next_delay(&state.retry, error.name(), random) {
                tokio::time::sleep(delay).await;
                visit.retries += 1;
                continue;
            }
            let catcher = state
                .catch
                .iter()
                .find(|c| matches_error(&c.error_equals, error.name()));
            let Some(catcher) = catcher else {
                return Err(error.into());
            };
            let context = self.context(visit);
            let done = flow::complete_catch(state, catcher, &visit.scope(&context), &error);
            let done = self.evaluated(state, previous, done).await?;
            return Ok((Some(catcher.next.clone()), done));
        }
    }

    /// Try a `Task`, `Parallel` or `Map` once.
    async fn attempt(&self, visit: &Visit<'_>, previous: &mut i64) -> Result<Completion, Stop> {
        let state = visit.state;
        if let Some(feature) = &state.unsupported {
            return Err(
                StateError::runtime(format!("winterbaume does not support {feature}")).into(),
            );
        }
        let mut context = self.context(visit);
        let result = match state.kind {
            StateType::Task => {
                let token = state
                    .resource()
                    .ends_with(".waitForTaskToken")
                    .then(|| self.engine.tokens.open(&self.execution_arn));
                if let Some(token) = &token {
                    context["Task"] = json!({"Token": token.token});
                }
                self.task(visit, &visit.scope(&context), token, previous)
                    .await?
            }
            StateType::Parallel => {
                self.parallel(visit, &visit.scope(&context), previous)
                    .await?
            }
            _ => self.map(visit, &visit.scope(&context), previous).await?,
        };
        let size = flow::check_size(&result, "result of the state");
        self.evaluated(state, previous, size).await?;
        let done = flow::complete(state, &visit.scope(&context), result);
        self.evaluated(state, previous, done).await
    }

    async fn task(
        &self,
        visit: &Visit<'_>,
        scope: &Scope<'_>,
        token: Option<OpenToken>,
        previous: &mut i64,
    ) -> Result<Value, Stop> {
        let state = visit.state;
        let arguments = flow::arguments(state, scope)
            .and_then(|a| flow::check_size(&a, "input of the task").map(|()| a));
        let arguments = self.evaluated(state, previous, arguments).await?;
        let limit = flow::timeout(state, scope, "TimeoutSeconds");
        let limit = self.evaluated(state, previous, limit).await?;
        let heartbeat = flow::timeout(state, scope, "HeartbeatSeconds");
        let heartbeat = self.evaluated(state, previous, heartbeat).await?;

        let resource = Resource::parse(state.resource());
        self.record(
            resource.event("Scheduled"),
            previous,
            resource.scheduled(&arguments, &self.region, limit, heartbeat),
        )
        .await?;
        let invocation = match &resource {
            Resource::Function(arn) => Ok(Invocation::direct(arn, &self.region, arguments)),
            Resource::Integration { service, action }
                if service == "lambda"
                    && matches!(action.as_str(), "invoke" | "invoke.waitForTaskToken") =>
            {
                Invocation::from_arguments(&arguments, &self.region)
            }
            _ => Err(StateError::new(
                TASK_FAILED,
                format!(
                    "winterbaume does not support the task resource '{}'",
                    state.resource()
                ),
            )),
        };
        let result = match invocation {
            Err(error) => Err(error),
            Ok(invocation) => {
                self.record(resource.event("Started"), previous, resource.details())
                    .await?;
                let work = self.work(&resource, invocation, token, heartbeat, previous);
                match limit {
                    None => work.await?,
                    // Dropping the work closes its task token.
                    Some(limit) => match tokio::time::timeout(limit, work).await {
                        Ok(result) => result?,
                        Err(_) => Err(StateError {
                            error: Some(TIMEOUT.to_string()),
                            cause: None,
                        }),
                    },
                }
            }
        };
        match result {
            Ok(result) => {
                let details = EventDetails {
                    output: Some(result.to_string()),
                    ..resource.details()
                };
                self.record(resource.event("Succeeded"), previous, details)
                    .await?;
                Ok(result)
            }
            Err(error) => {
                let details = EventDetails {
                    error: error.error.clone(),
                    cause: error.cause.clone(),
                    ..resource.details()
                };
                let timed_out = matches!(error.name(), TIMEOUT | HEARTBEAT_TIMEOUT);
                let event = if timed_out { "TimedOut" } else { "Failed" };
                self.record(resource.event(event), previous, details)
                    .await?;
                Err(error.into())
            }
        }
    }

    /// Invoke the function and, with a token, wait for the callback.
    async fn work(
        &self,
        resource: &Resource,
        invocation: Invocation,
        token: Option<OpenToken>,
        heartbeat: Option<Duration>,
        previous: &mut i64,
    ) -> Result<Result<Value, StateError>, Stop> {
        let invoke = invocation.send(self.engine.services.clone());
        let Some(mut token) = token else {
            return Ok(invoke.await.map(|mut result| match resource {
                Resource::Function(_) => result["Payload"].take(),
                Resource::Integration { .. } => result,
            }));
        };
        tokio::pin!(invoke);
        let mut submitted = false;
        let mut last_heard = Instant::now();
        loop {
            let silent = async {
                match heartbeat {
                    Some(heartbeat) => tokio::time::sleep_until(last_heard + heartbeat).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                // The function may call back before its invocation returns.
                signal = token.signals.recv() => match signal {
                    Some(Signal::Heartbeat) => last_heard = Instant::now(),
                    Some(Signal::Done(result)) => return Ok(result),
                    None => return Err(Stop::Closed),
                },
                answer = &mut invoke, if !submitted => match answer {
                    Ok(answer) => {
                        submitted = true;
                        let details = EventDetails {
                            output: Some(answer.to_string()),
                            ..resource.details()
                        };
                        self.record("TaskSubmitted", previous, details).await?;
                    }
                    Err(error) => return Ok(Err(error)),
                },
                () = silent => return Ok(Err(StateError {
                    error: Some(HEARTBEAT_TIMEOUT.to_string()),
                    cause: None,
                })),
            }
        }
    }

    async fn parallel(
        &self,
        visit: &Visit<'_>,
        scope: &Scope<'_>,
        previous: &mut i64,
    ) -> Result<Value, Stop> {
        let state = visit.state;
        let arguments = flow::arguments(state, scope);
        let input = self.evaluated(state, previous, arguments).await?;
        self.record("ParallelStateStarted", previous, EventDetails::default())
            .await?;
        let started = *previous;
        let mut branches: FuturesUnordered<_> = state
            .branches
            .iter()
            .enumerate()
            .map(|(index, branch)| {
                let (input, variables) = (input.clone(), visit.variables.clone());
                async move {
                    let mut previous = started;
                    let result = self.machine(branch, input, variables, &mut previous).await;
                    (index, result, previous)
                }
            })
            .collect();
        let mut results = vec![Value::Null; state.branches.len()];
        while let Some((index, result, last)) = branches.next().await {
            *previous = last;
            match result {
                Ok(output) => results[index] = output,
                Err(Stop::Failed(error)) => {
                    // Ends the other branches.
                    drop(branches);
                    self.record("ParallelStateFailed", previous, EventDetails::default())
                        .await?;
                    return Err(error.into());
                }
                Err(stop) => return Err(stop),
            }
        }
        self.record("ParallelStateSucceeded", previous, EventDetails::default())
            .await?;
        Ok(results.into())
    }

    async fn map(
        &self,
        visit: &Visit<'_>,
        scope: &Scope<'_>,
        previous: &mut i64,
    ) -> Result<Value, Stop> {
        let state = visit.state;
        let items = flow::map_items(state, scope);
        let (items, concurrency) = self.evaluated(state, previous, items).await?;
        let details = EventDetails {
            length: i32::try_from(items.len()).ok(),
            ..Default::default()
        };
        self.record("MapStateStarted", previous, details).await?;
        let started = *previous;
        let concurrency = match concurrency {
            0 => MAX_INLINE_CONCURRENCY,
            n => n.min(MAX_INLINE_CONCURRENCY),
        };
        let mut results = vec![Value::Null; items.len()];
        let mut waiting = items.into_iter().enumerate();
        let mut iterations = FuturesUnordered::new();
        loop {
            while iterations.len() < concurrency
                && let Some((index, item)) = waiting.next()
            {
                iterations.push(self.iteration(visit, scope, index, item, started));
            }
            let Some((index, result, last)) = iterations.next().await else {
                break;
            };
            *previous = last;
            match result {
                Ok(output) => results[index] = output,
                Err(Stop::Failed(error)) => {
                    // Ends the other iterations.
                    drop(iterations);
                    self.record("MapStateFailed", previous, EventDetails::default())
                        .await?;
                    return Err(error.into());
                }
                Err(stop) => return Err(stop),
            }
        }
        self.record("MapStateSucceeded", previous, EventDetails::default())
            .await?;
        Ok(results.into())
    }

    async fn iteration(
        &self,
        visit: &Visit<'_>,
        scope: &Scope<'_>,
        index: usize,
        item: Value,
        mut previous: i64,
    ) -> (usize, Result<Value, Stop>, i64) {
        let details = || EventDetails {
            name: Some(visit.state.name.clone()),
            index: i32::try_from(index).ok(),
            ..Default::default()
        };
        let result = async {
            self.record("MapIterationStarted", &mut previous, details())
                .await?;
            let mut context = scope.context.clone();
            context["Map"] =
                json!({"Item": {"Index": index, "Value": item, "Source": "STATE_DATA"}});
            let item_scope = Scope {
                context: &context,
                ..*scope
            };
            let input = flow::map_item_input(visit.state, &item_scope, item);
            let input = self.evaluated(visit.state, &mut previous, input).await;
            let result = match (input, visit.state.branches.first()) {
                (Ok(input), Some(processor)) => {
                    let variables = visit.variables.clone();
                    self.machine(processor, input, variables, &mut previous)
                        .await
                }
                (Ok(input), None) => Ok(input),
                (Err(stop), _) => Err(stop),
            };
            let event = match &result {
                Ok(_) => "MapIterationSucceeded",
                Err(Stop::Failed(_)) => "MapIterationFailed",
                Err(_) => return result,
            };
            self.record(event, &mut previous, details()).await?;
            result
        }
        .await;
        (index, result, previous)
    }
}

/// How an execution ended other than by success.
enum Ended {
    Stopped(Stop),
    /// The state machine's own `TimeoutSeconds` passed.
    TimedOut,
}

impl From<Stop> for Ended {
    fn from(stop: Stop) -> Self {
        Ended::Stopped(stop)
    }
}

impl Visit<'_> {
    fn scope<'a>(&'a self, context: &'a Value) -> Scope<'a> {
        Scope {
            input: self.input,
            context,
            variables: self.variables,
        }
    }
}

/// What a Task's `Resource` names.
enum Resource {
    /// A Lambda function, by its ARN.
    Function(String),
    /// `arn:aws:states:::<service>:<action>`.
    Integration { service: String, action: String },
}

impl Resource {
    fn parse(arn: &str) -> Self {
        let parts: Vec<&str> = arn.splitn(7, ':').collect();
        match parts[..] {
            ["arn", _, "lambda", _, _, "function", _] => Resource::Function(arn.to_string()),
            ["arn", _, "states", _, _, service, action] => Resource::Integration {
                service: service.to_string(),
                action: action.to_string(),
            },
            _ => Resource::Integration {
                service: String::new(),
                action: arn.to_string(),
            },
        }
    }

    /// The type of the history event for `what` happened to the task.
    fn event(&self, what: &str) -> &'static str {
        match (self, what) {
            (Resource::Function(_), "Scheduled") => "LambdaFunctionScheduled",
            (Resource::Function(_), "Started") => "LambdaFunctionStarted",
            (Resource::Function(_), "Succeeded") => "LambdaFunctionSucceeded",
            (Resource::Function(_), "TimedOut") => "LambdaFunctionTimedOut",
            (Resource::Function(_), _) => "LambdaFunctionFailed",
            (_, "Scheduled") => "TaskScheduled",
            (_, "Started") => "TaskStarted",
            (_, "Succeeded") => "TaskSucceeded",
            (_, "TimedOut") => "TaskTimedOut",
            _ => "TaskFailed",
        }
    }

    /// What every event of the task says.
    fn details(&self) -> EventDetails {
        match self {
            Resource::Function(_) => EventDetails::default(),
            Resource::Integration { service, action } => EventDetails {
                resource: Some(action.clone()),
                resource_type: Some(service.clone()),
                ..Default::default()
            },
        }
    }

    fn scheduled(
        &self,
        arguments: &Value,
        region: &str,
        limit: Option<Duration>,
        heartbeat: Option<Duration>,
    ) -> EventDetails {
        let details = EventDetails {
            input: Some(arguments.to_string()),
            timeout_in_seconds: seconds(limit),
            ..self.details()
        };
        match self {
            Resource::Function(arn) => EventDetails {
                resource: Some(arn.clone()),
                ..details
            },
            Resource::Integration { .. } => EventDetails {
                region: Some(region.to_string()),
                heartbeat_in_seconds: seconds(heartbeat),
                ..details
            },
        }
    }
}
