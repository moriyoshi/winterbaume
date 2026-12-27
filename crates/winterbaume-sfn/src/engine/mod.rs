//! Running executions ( opt-in: [`SfnService::with_execution`] ).
//!
//! Each execution is one tokio task that interprets the definition as it was
//! when the execution started, with `winterbaume-sfn-asl-eval`.  The state
//! lock is never held while anything is waited for.
//!
//! An execution ends once: whoever closes it first, the interpreter or
//! `StopExecution`, decides its status, and an interpreter that finds its
//! execution closed ( or gone ) gives up.
//!
//! [`SfnService::with_execution`]: crate::SfnService::with_execution

mod lambda;
mod run;
mod tokens;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::Value;
use tokio::sync::RwLock;
use tokio::task::{AbortHandle, JoinHandle};
use winterbaume_core::{DispatcherHandle, StateChangeNotifier};
use winterbaume_sfn_asl_eval::runtime_error::StateError;

use crate::state::{SfnError, StepFunctionsState};
use crate::types::{Execution, ExecutionStatus};
use crate::views::StepfunctionsStateView;
use tokens::{Signal, Tokens};

/// The most bytes of UTF-8 an execution's input or a task's output may have.
const MAX_DATA_BYTES: usize = winterbaume_sfn_asl_eval::flow::MAX_DATA_BYTES;

type State = Arc<RwLock<StepFunctionsState>>;

pub(crate) struct Engine {
    services: DispatcherHandle,
    notifier: Arc<StateChangeNotifier<StepfunctionsStateView>>,
    tokens: Tokens,
    /// The tasks of running executions, by execution ARN.
    running: Mutex<HashMap<String, AbortHandle>>,
}

impl Engine {
    pub fn new(
        services: DispatcherHandle,
        notifier: Arc<StateChangeNotifier<StepfunctionsStateView>>,
    ) -> Self {
        Self {
            services,
            notifier,
            tokens: Tokens::default(),
            running: Mutex::default(),
        }
    }

    fn running(&self) -> MutexGuard<'_, HashMap<String, AbortHandle>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether the calling task is the one that runs this execution now.  It
    /// is not when the execution was stopped, or when the state was replaced,
    /// after which another execution may have the same ARN.  To be asked
    /// under the state lock.
    fn runs_here(&self, execution_arn: &str) -> bool {
        self.running()
            .get(execution_arn)
            .is_some_and(|task| Some(task.id()) == tokio::task::try_id())
    }

    /// Give up the executions whose ARN `gone` accepts, because the state
    /// they are in is being replaced.  To be called under the state lock.
    pub fn forget(&self, gone: impl Fn(&str) -> bool) {
        let forgotten: Vec<_> = self
            .running()
            .extract_if(|execution_arn, _| gone(execution_arn))
            .collect();
        for (execution_arn, task) in forgotten {
            task.abort();
            self.tokens.close_all(&execution_arn);
        }
    }

    /// Start an execution.  The handle is that of its task; `None` when an
    /// execution with this name and input is running already.
    pub async fn start(
        self: &Arc<Self>,
        state: &State,
        state_machine_arn: &str,
        name: Option<&str>,
        input: Option<&str>,
        account_id: &str,
        region: &str,
    ) -> Result<(Execution, Option<JoinHandle<()>>), SfnError> {
        let input = input.unwrap_or("{}");
        if input.len() > MAX_DATA_BYTES {
            return Err(SfnError::InvalidExecutionInput(format!(
                "the input is longer than {MAX_DATA_BYTES} bytes"
            )));
        }
        let value: Value = serde_json::from_str(input)
            .map_err(|e| SfnError::InvalidExecutionInput(e.to_string()))?;

        let mut guard = state.write().await;
        let (execution, new) =
            guard.open_execution(state_machine_arn, name, input, account_id, region)?;
        if !new {
            return Ok((execution, None));
        }
        let run = run::Run::new(
            Arc::clone(self),
            Arc::clone(state),
            guard.describe_state_machine(state_machine_arn)?,
            &execution,
            value,
            (account_id, region),
        );
        // Still under the state lock, so that the task cannot end, nor the
        // execution be stopped, before its handle is kept.
        let task = tokio::spawn(run.execute());
        self.running()
            .insert(execution.execution_arn.clone(), task.abort_handle());
        Ok((execution, Some(task)))
    }

    /// `StopExecution`.  An execution that has ended stays as it is.
    pub async fn stop(
        &self,
        state: &State,
        execution_arn: &str,
        error: Option<String>,
        cause: Option<String>,
    ) -> Result<Execution, SfnError> {
        let mut state = state.write().await;
        self.abort(&mut state, execution_arn, error, cause);
        state.describe_execution(execution_arn).cloned()
    }

    /// End the running executions of a state machine that is being deleted.
    pub fn stop_all(&self, state: &mut StepFunctionsState, state_machine_arn: &str) {
        let running: Vec<String> = state
            .list_executions(state_machine_arn)
            .unwrap_or_default()
            .iter()
            .filter(|e| e.status == ExecutionStatus::Running)
            .map(|e| e.execution_arn.clone())
            .collect();
        for execution_arn in running {
            self.abort(state, &execution_arn, None, None);
        }
    }

    fn abort(
        &self,
        state: &mut StepFunctionsState,
        execution_arn: &str,
        error: Option<String>,
        cause: Option<String>,
    ) {
        let previous = state
            .execution_history
            .get(execution_arn)
            .map_or(0, |events| events.len() as i64);
        state.close_execution(
            execution_arn,
            ExecutionStatus::Aborted,
            previous,
            None,
            error,
            cause,
        );
        if let Some(task) = self.running().remove(execution_arn) {
            task.abort();
        }
        self.tokens.close_all(execution_arn);
    }

    /// Whether the token is of a task of this engine, rather than one put
    /// into the state by [`StepFunctionsState::register_task_token`].
    pub fn knows_token(&self, token: &str) -> bool {
        self.tokens.knows(token)
    }

    pub fn task_success(&self, token: &str, output: &str) -> Result<(), SfnError> {
        if output.len() > MAX_DATA_BYTES {
            return Err(SfnError::InvalidOutput(format!(
                "the output is longer than {MAX_DATA_BYTES} bytes"
            )));
        }
        let output =
            serde_json::from_str(output).map_err(|e| SfnError::InvalidOutput(e.to_string()))?;
        self.tokens.send(token, Signal::Done(Ok(output)))
    }

    pub fn task_failure(
        &self,
        token: &str,
        error: Option<String>,
        cause: Option<String>,
    ) -> Result<(), SfnError> {
        self.tokens
            .send(token, Signal::Done(Err(StateError { error, cause })))
    }

    pub fn task_heartbeat(&self, token: &str) -> Result<(), SfnError> {
        self.tokens.send(token, Signal::Heartbeat)
    }
}
