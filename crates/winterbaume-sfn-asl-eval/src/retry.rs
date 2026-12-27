//! Matching Error Names, and the retry policy.

use std::time::Duration;

use serde_json::Value;

use crate::definition::error_equals;
use crate::runtime_error::{
    ALL, DATA_LIMIT_EXCEEDED, HEARTBEAT_TIMEOUT, RUNTIME, TASK_FAILED, TIMEOUT,
};

/// The largest `IntervalSeconds` and `MaxAttempts` AWS accepts.
const MAX_SECONDS: f64 = 99_999_999.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Retrier {
    pub error_equals: Vec<String>,
    pub interval_seconds: f64,
    pub max_attempts: u64,
    pub backoff_rate: f64,
    pub max_delay_seconds: Option<f64>,
    /// `JitterStrategy: FULL`.
    pub full_jitter: bool,
}

impl Retrier {
    pub fn parse(value: &Value) -> Result<Self, String> {
        let number = |field: &str, minimum: f64| match value.get(field) {
            None => Ok(None),
            Some(v) => v
                .as_f64()
                .filter(|n| *n >= minimum)
                .map(Some)
                .ok_or_else(|| format!("{field} must be a number of at least {minimum}")),
        };
        Ok(Self {
            error_equals: error_equals(value)?,
            interval_seconds: number("IntervalSeconds", 1.0)?.unwrap_or(1.0),
            max_attempts: number("MaxAttempts", 0.0)?.unwrap_or(3.0) as u64,
            backoff_rate: number("BackoffRate", 1.0)?.unwrap_or(2.0),
            max_delay_seconds: number("MaxDelaySeconds", 1.0)?,
            full_jitter: match value.get("JitterStrategy").map(Value::as_str) {
                None | Some(Some("NONE")) => false,
                Some(Some("FULL")) => true,
                _ => return Err("JitterStrategy must be FULL or NONE".into()),
            },
        })
    }

    /// The wait before retry number `attempt` ( from 0 ), before jitter.
    pub fn delay(&self, attempt: u64) -> Duration {
        let exponent = i32::try_from(attempt).unwrap_or(i32::MAX);
        let seconds = self.interval_seconds * self.backoff_rate.powi(exponent);
        Duration::from_secs_f64(
            seconds
                .min(self.max_delay_seconds.unwrap_or(MAX_SECONDS))
                .min(MAX_SECONDS),
        )
    }
}

/// Whether an `ErrorEquals` list takes the error `name`.
pub fn matches_error(error_equals: &[String], name: &str) -> bool {
    error_equals.iter().any(|wanted| match wanted.as_str() {
        ALL => !matches!(name, RUNTIME | DATA_LIMIT_EXCEEDED),
        TASK_FAILED => !matches!(
            name,
            TIMEOUT | HEARTBEAT_TIMEOUT | RUNTIME | DATA_LIMIT_EXCEEDED
        ),
        // A missed heartbeat is a timeout too.
        TIMEOUT => matches!(name, TIMEOUT | HEARTBEAT_TIMEOUT),
        // Never retriable or catchable, whatever names it.
        RUNTIME => false,
        wanted => wanted == name,
    })
}

/// How often each retrier of a state was used in this visit to the state.
#[derive(Debug, Clone, Default)]
pub struct RetryCounts(Vec<u64>);

impl RetryCounts {
    /// The wait before the next attempt, or `None` when the error is not to
    /// be retried ( any more ).  `random` gives a number in `0..=1` for
    /// jitter.
    pub fn next_delay(
        &mut self,
        retriers: &[Retrier],
        name: &str,
        random: impl FnOnce() -> f64,
    ) -> Option<Duration> {
        let index = retriers
            .iter()
            .position(|r| matches_error(&r.error_equals, name))?;
        self.0.resize(retriers.len(), 0);
        let (retrier, used) = (&retriers[index], &mut self.0[index]);
        if *used >= retrier.max_attempts {
            return None;
        }
        let delay = retrier.delay(*used);
        *used += 1;
        Some(if retrier.full_jitter {
            delay.mul_f64(random().clamp(0.0, 1.0))
        } else {
            delay
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn retrier(value: Value) -> Retrier {
        Retrier::parse(&value).unwrap()
    }

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn wildcards_leave_out_what_aws_leaves_out() {
        let all = names(&["States.ALL"]);
        assert!(matches_error(&all, "MyError"));
        assert!(matches_error(&all, "States.Timeout"));
        assert!(!matches_error(&all, "States.Runtime"));
        assert!(!matches_error(&all, "States.DataLimitExceeded"));
        let failed = names(&["States.TaskFailed"]);
        assert!(matches_error(&failed, "MyError"));
        assert!(!matches_error(&failed, "States.Timeout"));
        assert!(matches_error(
            &names(&["States.DataLimitExceeded"]),
            "States.DataLimitExceeded"
        ));
        assert!(matches_error(
            &names(&["States.Timeout"]),
            "States.HeartbeatTimeout"
        ));
        assert!(!matches_error(
            &names(&["States.HeartbeatTimeout"]),
            "States.Timeout"
        ));
    }

    #[test]
    fn defaults_are_one_second_three_attempts_and_doubling() {
        let retriers = [retrier(json!({"ErrorEquals": ["States.ALL"]}))];
        let mut counts = RetryCounts::default();
        let mut waits = Vec::new();
        while let Some(delay) = counts.next_delay(&retriers, "E", || 1.0) {
            waits.push(delay.as_secs());
        }
        assert_eq!(waits, [1, 2, 4]);
    }

    /// The "complex retry scenario" of the States Language specification.
    #[test]
    fn retriers_count_separately_and_the_first_match_decides() {
        let retriers = [
            retrier(
                json!({"ErrorEquals": ["ErrorA", "ErrorB"], "IntervalSeconds": 1,
                "BackoffRate": 2, "MaxAttempts": 2}),
            ),
            retrier(json!({"ErrorEquals": ["ErrorC"], "IntervalSeconds": 5})),
        ];
        let mut counts = RetryCounts::default();
        let mut next = |name| {
            counts
                .next_delay(&retriers, name, || 1.0)
                .map(|d| d.as_secs())
        };
        assert_eq!(next("ErrorA"), Some(1));
        assert_eq!(next("ErrorB"), Some(2));
        assert_eq!(next("ErrorC"), Some(5));
        assert_eq!(next("ErrorB"), None);
    }

    #[test]
    fn delays_are_capped_and_jittered() {
        let capped = retrier(json!({"ErrorEquals": ["E"], "IntervalSeconds": 3,
            "MaxDelaySeconds": 4, "JitterStrategy": "FULL", "MaxAttempts": 5}));
        assert_eq!(capped.delay(1).as_secs(), 4);
        assert_eq!(capped.delay(u64::MAX).as_secs(), 4);
        let delay = RetryCounts::default().next_delay(&[capped], "E", || 0.5);
        assert_eq!(delay, Some(Duration::from_millis(1500)));
    }

    #[test]
    fn invalid_retriers_are_refused() {
        for value in [
            json!({"ErrorEquals": []}),
            json!({"ErrorEquals": ["E"], "BackoffRate": 0.5}),
            json!({"ErrorEquals": ["E"], "IntervalSeconds": 0}),
            json!({"ErrorEquals": ["E"], "JitterStrategy": "SOME"}),
        ] {
            assert!(Retrier::parse(&value).is_err(), "{value}");
        }
    }
}
