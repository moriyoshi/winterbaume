//! Task tokens of `.waitForTaskToken` tasks.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::Value;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use winterbaume_sfn_asl_eval::runtime_error::StateError;

use crate::state::SfnError;

/// What a worker says about its task.
#[derive(Debug)]
pub(super) enum Signal {
    Heartbeat,
    Done(Result<Value, StateError>),
}

/// How many closed tokens are remembered.  AWS answers differently for an old
/// token than for an unknown one, but a server may run for a long time.
const MAX_CLOSED: usize = 10_000;

#[derive(Debug)]
struct Task {
    execution_arn: String,
    signals: UnboundedSender<Signal>,
}

#[derive(Debug, Default)]
struct Known {
    open: HashMap<String, Task>,
    closed: HashSet<String>,
    /// The closed tokens, the oldest first.
    order: VecDeque<String>,
}

impl Known {
    fn close(&mut self, token: &str) {
        if self.open.remove(token).is_none() {
            return;
        }
        self.closed.insert(token.to_string());
        self.order.push_back(token.to_string());
        if self.order.len() > MAX_CLOSED
            && let Some(oldest) = self.order.pop_front()
        {
            self.closed.remove(&oldest);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct Tokens(Arc<Mutex<Known>>);

/// A token whose task is waiting.  Dropping it closes the token.
pub(super) struct OpenToken {
    pub token: String,
    pub signals: UnboundedReceiver<Signal>,
    tokens: Tokens,
}

impl Drop for OpenToken {
    fn drop(&mut self) {
        self.tokens.lock().close(&self.token);
    }
}

impl Tokens {
    fn lock(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn open(&self, execution_arn: &str) -> OpenToken {
        // Two UUIDs: opaque, URL-safe and not to be guessed.
        let token = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        let (sender, signals) = unbounded_channel();
        self.lock().open.insert(
            token.clone(),
            Task {
                execution_arn: execution_arn.to_string(),
                signals: sender,
            },
        );
        OpenToken {
            token,
            signals,
            tokens: self.clone(),
        }
    }

    /// Whether the engine made this token, as far as it remembers.
    pub fn knows(&self, token: &str) -> bool {
        let known = self.lock();
        known.open.contains_key(token) || known.closed.contains(token)
    }

    /// Pass a signal to the task.  `Done` closes the token.
    pub fn send(&self, token: &str, signal: Signal) -> Result<(), SfnError> {
        let mut known = self.lock();
        let Some(task) = known.open.get(token) else {
            return Err(if known.closed.contains(token) {
                SfnError::TaskTimedOut(token.to_string())
            } else {
                SfnError::TaskDoesNotExist(token.to_string())
            });
        };
        let done = matches!(signal, Signal::Done(_));
        let sent = task.signals.send(signal).is_ok();
        if done || !sent {
            known.close(token);
        }
        sent.then_some(())
            .ok_or_else(|| SfnError::TaskTimedOut(token.to_string()))
    }

    /// Close the tokens of an execution that has ended.
    pub fn close_all(&self, execution_arn: &str) {
        let mut known = self.lock();
        let tokens: Vec<String> = known
            .open
            .iter()
            .filter(|(_, task)| task.execution_arn == execution_arn)
            .map(|(token, _)| token.clone())
            .collect();
        for token in tokens {
            known.close(&token);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_latest_closed_tokens_are_remembered() {
        let tokens = Tokens::default();
        let first = tokens.open("arn").token.clone();
        assert!(matches!(
            tokens.send(&first, Signal::Heartbeat),
            Err(SfnError::TaskTimedOut(_))
        ));
        let waiting = tokens.open("arn");
        for _ in 0..MAX_CLOSED {
            tokens.open("arn");
        }
        assert!(!tokens.knows(&first));
        assert!(matches!(
            tokens.send(&first, Signal::Heartbeat),
            Err(SfnError::TaskDoesNotExist(_))
        ));
        assert!(tokens.send(&waiting.token, Signal::Heartbeat).is_ok());
        let known = tokens.lock();
        assert_eq!(
            (known.open.len(), known.closed.len(), known.order.len()),
            (1, MAX_CLOSED, MAX_CLOSED)
        );
    }
}
