//! Errors a state machine execution can observe, retry on and catch.

use serde_json::{Value, json};

pub const ALL: &str = "States.ALL";
pub const TIMEOUT: &str = "States.Timeout";
pub const HEARTBEAT_TIMEOUT: &str = "States.HeartbeatTimeout";
pub const TASK_FAILED: &str = "States.TaskFailed";
pub const RUNTIME: &str = "States.Runtime";
pub const DATA_LIMIT_EXCEEDED: &str = "States.DataLimitExceeded";
pub const QUERY_EVALUATION_ERROR: &str = "States.QueryEvaluationError";
pub const PARAMETER_PATH_FAILURE: &str = "States.ParameterPathFailure";
pub const RESULT_PATH_MATCH_FAILURE: &str = "States.ResultPathMatchFailure";
pub const INTRINSIC_FAILURE: &str = "States.IntrinsicFailure";
pub const NO_CHOICE_MATCHED: &str = "States.NoChoiceMatched";

/// An Error Name and, usually, its human-readable cause.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}: {}", self.error.as_deref().unwrap_or(""), self.cause.as_deref().unwrap_or(""))]
pub struct StateError {
    /// `None` only for a `Fail` state that names no error.
    pub error: Option<String>,
    pub cause: Option<String>,
}

impl StateError {
    pub fn new(error: impl Into<String>, cause: impl Into<String>) -> Self {
        Self {
            error: Some(error.into()),
            cause: Some(cause.into()),
        }
    }

    pub fn runtime(cause: impl Into<String>) -> Self {
        Self::new(RUNTIME, cause)
    }

    pub fn query(cause: impl Into<String>) -> Self {
        Self::new(QUERY_EVALUATION_ERROR, cause)
    }

    /// The Error Name to match retriers and catchers with.
    pub fn name(&self) -> &str {
        self.error.as_deref().unwrap_or("")
    }

    /// The Error Output a catcher sees.
    pub fn output(&self) -> Value {
        json!({
            "Error": self.name(),
            "Cause": self.cause.as_deref().unwrap_or(""),
        })
    }
}
