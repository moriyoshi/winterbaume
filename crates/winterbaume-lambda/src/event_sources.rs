//! Event source mappings that poll their SQS queue and invoke the function
//! ( opt-in: [`LambdaService::with_event_sources`] ).
//!
//! Each active mapping has one tokio task, which reads the mapping afresh
//! before every poll, so updates, `DeleteEventSourceMapping` and restored
//! state take effect without the task being told.  Tasks are only ever
//! started from outside, by [`EventSources::sync`].
//!
//! The queue is reached through the services' dispatcher, as an AWS SDK
//! would, so nothing here depends on the SQS crate.  Hiding messages,
//! retrying them after the visibility timeout, moving them to a dead-letter
//! queue and holding back FIFO message groups are all the queue's doing.
//!
//! [`LambdaService::with_event_sources`]: crate::LambdaService::with_event_sources

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::sync::RwLock;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{Instant, sleep};
use winterbaume_core::{BlobStore, DispatcherHandle, MockRequest};

use crate::execution::{FunctionTarget, InvocationOutcome, InvokeRequest, LambdaExecutor};
use crate::state::{LambdaState, split_function_ref};
use crate::types::EventSourceMapping;

/// Pause between two looks at a queue that had nothing to give.
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// Pause after the first failed poll; doubled by each further one in a row.
const RETRY_INTERVAL: Duration = Duration::from_secs(1);
const MAX_RETRY_INTERVAL: Duration = Duration::from_secs(8);
/// The most messages one `ReceiveMessage` returns.
const RECEIVE_MAX: usize = 10;
/// `BatchSize` of an SQS mapping that has none.
pub(crate) const DEFAULT_SQS_BATCH_SIZE: i32 = 10;
/// Batches processed at once without `ScalingConfig.MaximumConcurrency`:
/// what Lambda starts with.  It is not scaled up from there.
const DEFAULT_CONCURRENCY: usize = 5;
/// The payload quota of a synchronous invocation.
const MAX_EVENT_BYTES: usize = 6 * 1024 * 1024;
const REPORT_BATCH_ITEM_FAILURES: &str = "ReportBatchItemFailures";

type State = Arc<RwLock<LambdaState>>;
/// Account, region and UUID of a mapping.
type Key = (String, String, String);
type Pollers = Arc<Mutex<HashMap<Key, JoinHandle<()>>>>;

fn lock(pollers: &Pollers) -> MutexGuard<'_, HashMap<Key, JoinHandle<()>>> {
    pollers.lock().unwrap_or_else(|e| e.into_inner())
}

/// The pollers of a Lambda service.  Dropping it stops them.
pub(crate) struct EventSources {
    services: DispatcherHandle,
    pollers: Pollers,
}

impl EventSources {
    pub fn new(services: DispatcherHandle) -> Self {
        Self {
            services,
            pollers: Pollers::default(),
        }
    }

    /// Start a poller for every active SQS mapping of a scope that has none.
    pub async fn sync(
        &self,
        account_id: &str,
        region: &str,
        state: &State,
        blobs: &Arc<BlobStore>,
        executor: &Arc<dyn LambdaExecutor>,
    ) {
        let guard = state.read().await;
        // The state stays locked: a poller leaves under the same two locks,
        // so none can be missed between being needed and being found.
        let mut pollers = lock(&self.pollers);
        for mapping in guard.event_source_mappings.values() {
            if !is_active(mapping) {
                continue;
            }
            let key = (
                account_id.to_string(),
                region.to_string(),
                mapping.uuid.clone(),
            );
            // A finished task is one whose runtime has gone.
            if pollers.get(&key).is_some_and(|task| !task.is_finished()) {
                continue;
            }
            let poller = Poller {
                key: key.clone(),
                state: Arc::clone(state),
                blobs: Arc::clone(blobs),
                executor: Arc::clone(executor),
                services: self.services.clone(),
                pollers: Arc::clone(&self.pollers),
            };
            pollers.insert(key, tokio::spawn(Arc::new(poller).run()));
        }
    }
}

impl Drop for EventSources {
    fn drop(&mut self) {
        for (_, task) in lock(&self.pollers).drain() {
            task.abort();
        }
    }
}

/// The region, account and name of the queue with this ARN.
fn split_queue_arn(arn: &str) -> Option<(&str, &str, &str)> {
    match arn.split(':').collect::<Vec<_>>().as_slice() {
        ["arn", _, "sqs", region, account, name]
            if !name.is_empty()
                && !region.is_empty()
                && region
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-') =>
        {
            Some((region, account, name))
        }
        _ => None,
    }
}

pub(crate) fn is_sqs(event_source_arn: &str) -> bool {
    split_queue_arn(event_source_arn).is_some()
}

fn is_active(mapping: &EventSourceMapping) -> bool {
    mapping.enabled && mapping.event_source_arn.as_deref().is_some_and(is_sqs)
}

/// What one poll goes by, cloned out of the state.
struct Plan {
    queue: Queue,
    batch_size: usize,
    window: Duration,
    concurrency: usize,
    report_failures: bool,
    /// The function to invoke, with the ARN it is invoked by, or why it
    /// cannot be.
    function: Result<(FunctionTarget, String), String>,
}

#[derive(Clone)]
struct Queue {
    arn: String,
    region: String,
    url: String,
}

/// Messages on their way to the function, as `Records` of its event.
type Records = Vec<Value>;

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value.get(name).and_then(Value::as_str).unwrap_or_default()
}

struct Poller {
    key: Key,
    state: State,
    blobs: Arc<BlobStore>,
    executor: Arc<dyn LambdaExecutor>,
    services: DispatcherHandle,
    pollers: Pollers,
}

impl Poller {
    fn uuid(&self) -> &str {
        &self.key.2
    }

    async fn run(self: Arc<Self>) {
        let mut running = JoinSet::new();
        let mut failures = 0u32;
        let mut last_problem = String::new();
        loop {
            while running.try_join_next().is_some() {}
            let Some(plan) = self.plan().await else {
                // Disabled or deleted: finish what was received, then go.
                if running.join_next().await.is_none() && self.leave().await {
                    return;
                }
                continue;
            };
            if running.len() >= plan.concurrency {
                running.join_next().await;
                continue;
            }
            let concurrency = plan.concurrency;
            match self.poll(plan).await {
                Ok(None) => {
                    failures = 0;
                    last_problem.clear();
                    sleep(POLL_INTERVAL).await;
                }
                Ok(Some((batch, records))) => {
                    failures = 0;
                    last_problem.clear();
                    let batch = Arc::new(batch);
                    for records in split_records(records) {
                        while running.len() >= concurrency {
                            running.join_next().await;
                        }
                        let (poller, batch) = (Arc::clone(&self), Arc::clone(&batch));
                        running.spawn(async move { poller.deliver(&batch, records).await });
                    }
                }
                Err(problem) => {
                    if problem != last_problem {
                        tracing::warn!(
                            mapping = self.uuid(),
                            %problem,
                            "a Lambda event source mapping cannot process its queue; \
                             messages are left in it"
                        );
                        last_problem = problem;
                    }
                    sleep((RETRY_INTERVAL * (1 << failures.min(3))).min(MAX_RETRY_INTERVAL)).await;
                    failures += 1;
                }
            }
        }
    }

    /// Take this poller off the list, unless its mapping is active again.
    async fn leave(&self) -> bool {
        let state = self.state.read().await;
        if state
            .event_source_mappings
            .get(self.uuid())
            .is_some_and(is_active)
        {
            return false;
        }
        lock(&self.pollers).remove(&self.key);
        true
    }

    async fn is_active(&self) -> bool {
        let state = self.state.read().await;
        state
            .event_source_mappings
            .get(self.uuid())
            .is_some_and(is_active)
    }

    /// What to poll and invoke now; `None` when the mapping is not active.
    async fn plan(&self) -> Option<Plan> {
        let state = self.state.read().await;
        let mapping = state
            .event_source_mappings
            .get(self.uuid())
            .filter(|m| is_active(m))?;
        let arn = mapping.event_source_arn.as_deref()?;
        let (region, account, name) = split_queue_arn(arn)?;
        let settings = &mapping.settings;

        let mut batch_size = mapping.batch_size.unwrap_or(DEFAULT_SQS_BATCH_SIZE).max(1) as usize;
        let mut window = settings.maximum_batching_window_in_seconds.unwrap_or(0);
        if name.ends_with(".fifo") {
            // More takes provisioned mode, which is not modelled.
            batch_size = batch_size.min(RECEIVE_MAX);
            window = 0;
        }

        let (name_of_function, qualifier) = split_function_ref(&mapping.function_arn);
        let function = state
            .resolve_qualifier(&name_of_function, qualifier.as_deref())
            .map_err(|e| e.to_string())
            .and_then(|version| {
                crate::execution::runnable_target(
                    &state,
                    Arc::clone(&self.blobs),
                    self.executor.as_ref(),
                    &name_of_function,
                    &version,
                )
                .map_err(|reason| cannot_run(reason.as_str()))
            })
            .map(|target| {
                let arn = target.qualified_arn(qualifier.as_deref());
                (target, arn)
            });
        Some(Plan {
            queue: Queue {
                arn: arn.to_string(),
                region: region.to_string(),
                url: format!("https://sqs.{region}.amazonaws.com/{account}/{name}"),
            },
            batch_size,
            window: Duration::from_secs(window.clamp(0, 300) as u64),
            concurrency: settings
                .scaling_config
                .as_ref()
                .and_then(|c| c.maximum_concurrency)
                .map_or(DEFAULT_CONCURRENCY, |n| n.max(1) as usize),
            report_failures: settings
                .function_response_types
                .iter()
                .flatten()
                .any(|t| t == REPORT_BATCH_ITEM_FAILURES),
            function,
        })
    }

    /// Receive a batch, if there is one and the function can be run.
    ///
    /// Receiving a message counts towards its queue's `maxReceiveCount`, so
    /// nothing is received for a function that is known not to run.
    async fn poll(&self, plan: Plan) -> Result<Option<(Batch, Records)>, String> {
        if !self.has_messages(&plan.queue).await? {
            return Ok(None);
        }
        let (target, invoked_arn) = plan.function?;
        self.executor
            .prepare(&target)
            .await
            .map_err(|reason| cannot_run(reason.as_str()))?;
        // Preparing may have taken long, for example to fetch an image.
        if !self.is_active().await {
            return Ok(None);
        }

        let mut records: Records = Vec::new();
        let mut bytes = 0;
        let started = Instant::now();
        loop {
            let wanted = (plan.batch_size - records.len()).min(RECEIVE_MAX);
            let received = match self.receive(&plan.queue, wanted).await {
                Ok(received) => received,
                Err(problem) if records.is_empty() => return Err(problem),
                Err(_) => break,
            };
            let short = received.len() < wanted;
            if records.is_empty() && received.is_empty() {
                return Ok(None);
            }
            for record in received {
                bytes += record.to_string().len();
                // A message that was hidden for less than the window may
                // come again; only its latest receipt handle matters.
                let id = text(&record, "messageId");
                match records.iter_mut().find(|r| text(r, "messageId") == id) {
                    Some(earlier) => *earlier = record,
                    None => records.push(record),
                }
            }
            if records.len() >= plan.batch_size || bytes >= MAX_EVENT_BYTES {
                break;
            }
            if short {
                let left = plan.window.saturating_sub(started.elapsed());
                if left.is_zero() {
                    break;
                }
                sleep(left.min(POLL_INTERVAL)).await;
            } else if !plan.window.is_zero() && started.elapsed() >= plan.window {
                break;
            }
            if !self.is_active().await {
                break;
            }
        }
        let batch = Batch {
            queue: plan.queue,
            report_failures: plan.report_failures,
            target,
            invoked_arn,
        };
        Ok(Some((batch, records)))
    }

    async fn has_messages(&self, queue: &Queue) -> Result<bool, String> {
        let answer = self
            .sqs(
                queue,
                "GetQueueAttributes",
                json!({"AttributeNames": ["ApproximateNumberOfMessages"]}),
            )
            .await?;
        Ok(answer
            .pointer("/Attributes/ApproximateNumberOfMessages")
            .and_then(Value::as_str)
            .is_some_and(|count| count != "0"))
    }

    async fn receive(&self, queue: &Queue, max: usize) -> Result<Records, String> {
        let mut answer = self
            .sqs(
                queue,
                "ReceiveMessage",
                json!({
                    "MaxNumberOfMessages": max,
                    "WaitTimeSeconds": 0,
                    "MessageSystemAttributeNames": ["All"],
                    "MessageAttributeNames": ["All"],
                }),
            )
            .await?;
        let messages = match answer.get_mut("Messages").map(Value::take) {
            Some(Value::Array(messages)) => messages,
            _ => Vec::new(),
        };
        Ok(messages.iter().map(|m| record_from(m, queue)).collect())
    }

    /// Invoke the function with these records, and delete those that it
    /// processed from the queue.
    async fn deliver(&self, batch: &Batch, records: Records) {
        let event = json!({ "Records": records });
        let request = InvokeRequest::new(batch.invoked_arn.clone(), event.to_string().into());
        let outcome = match self.executor.invoke(batch.target.clone(), request).await {
            Ok(outcome) => outcome,
            Err(reason) => {
                tracing::warn!(
                    mapping = self.uuid(),
                    problem = cannot_run(reason.as_str()),
                    "a batch of a Lambda event source mapping was not processed"
                );
                return;
            }
        };
        let failed = match failed_messages(&records, &outcome, batch.report_failures) {
            Ok(failed) => failed,
            Err(problem) => {
                tracing::info!(
                    mapping = self.uuid(),
                    problem,
                    "a batch of a Lambda event source mapping failed"
                );
                return;
            }
        };
        for record in &records {
            if failed.contains(text(record, "messageId")) {
                continue;
            }
            // One by one, so that a message which is gone, because the queue
            // was purged or deleted, does not keep the others.
            if let Err(problem) = self
                .sqs(
                    &batch.queue,
                    "DeleteMessage",
                    json!({"ReceiptHandle": text(record, "receiptHandle")}),
                )
                .await
            {
                tracing::debug!(mapping = self.uuid(), %problem, "cannot delete a message");
            }
        }
    }

    /// Call SQS on the queue.
    async fn sqs(&self, queue: &Queue, action: &str, mut input: Value) -> Result<Value, String> {
        let dispatcher = self.services.dispatcher().ok_or(
            "the services are not connected to the Lambda service: call `connect` on the \
             DispatcherHandle given to LambdaService::with_event_sources",
        )?;
        input["QueueUrl"] = queue.url.as_str().into();
        let mut headers = http::HeaderMap::new();
        headers.insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/x-amz-json-1.0"),
        );
        headers.insert(
            "x-amz-target",
            format!("AmazonSQS.{action}")
                .parse()
                .map_err(|_| format!("{action} is not an SQS action"))?,
        );
        let response = dispatcher
            .dispatch(MockRequest {
                method: "POST".to_string(),
                uri: format!("https://sqs.{}.amazonaws.com/", queue.region),
                headers,
                body: input.to_string().into(),
            })
            .await;
        if response.status >= 300 {
            let body = String::from_utf8_lossy(&response.body);
            return Err(format!("{action} on {} failed: {body}", queue.arn));
        }
        if response.body.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&response.body)
            .map_err(|e| format!("{action} on {} gave no JSON: {e}", queue.arn))
    }
}

/// What to do with the records received in one poll.
struct Batch {
    queue: Queue,
    report_failures: bool,
    target: FunctionTarget,
    invoked_arn: String,
}

fn cannot_run(reason: &str) -> String {
    format!("the function cannot be run: {reason}")
}

/// A message of a `ReceiveMessage` answer as a record of the function's event.
fn record_from(message: &Value, queue: &Queue) -> Value {
    let attributes: Map<String, Value> = message
        .get("MessageAttributes")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(name, attribute)| {
            let mut record = Map::new();
            for (from, to) in [
                ("StringValue", "stringValue"),
                ("BinaryValue", "binaryValue"),
            ] {
                if let Some(value) = attribute.get(from).filter(|v| !v.is_null()) {
                    record.insert(to.to_string(), value.clone());
                }
            }
            record.insert("stringListValues".to_string(), json!([]));
            record.insert("binaryListValues".to_string(), json!([]));
            record.insert("dataType".to_string(), text(attribute, "DataType").into());
            (name.clone(), record.into())
        })
        .collect();
    json!({
        "messageId": text(message, "MessageId"),
        "receiptHandle": text(message, "ReceiptHandle"),
        "body": text(message, "Body"),
        "attributes": message.get("Attributes").cloned().unwrap_or_else(|| json!({})),
        "messageAttributes": attributes,
        "md5OfBody": text(message, "MD5OfBody"),
        "eventSource": "aws:sqs",
        "eventSourceARN": queue.arn,
        "awsRegion": queue.region,
    })
}

/// Split records so that each part fits into the payload of an invocation.
fn split_records(records: Records) -> Vec<Records> {
    let mut parts: Vec<Records> = Vec::new();
    let mut bytes = MAX_EVENT_BYTES;
    for record in records {
        // With the comma, and room for `{"Records":[]}`.
        let length = record.to_string().len() + 1;
        if bytes + length > MAX_EVENT_BYTES - 16 {
            parts.push(Vec::new());
            bytes = 0;
        }
        bytes += length;
        if let Some(part) = parts.last_mut() {
            part.push(record);
        }
    }
    parts
}

/// The ids of the messages to leave in the queue; `Err` when that is the
/// whole batch.
fn failed_messages(
    records: &[Value],
    outcome: &InvocationOutcome,
    report_failures: bool,
) -> Result<HashSet<String>, &'static str> {
    if outcome.function_error.is_some() {
        return Err("the function returned an error");
    }
    if !report_failures || outcome.payload.trim_ascii().is_empty() {
        return Ok(HashSet::new());
    }
    let response: Value = serde_json::from_slice(&outcome.payload)
        .map_err(|_| "the function's response is not valid JSON")?;
    let failures = match &response {
        Value::Null => return Ok(HashSet::new()),
        Value::Object(response) => match response.get("batchItemFailures") {
            None | Some(Value::Null) => return Ok(HashSet::new()),
            Some(Value::Array(failures)) => failures,
            Some(_) => return Err("batchItemFailures is not a list"),
        },
        _ => return Err("the function's response is not a batch response"),
    };
    failures
        .iter()
        .map(|failure| {
            let id = text(failure, "itemIdentifier");
            if !id.is_empty() && records.iter().any(|r| text(r, "messageId") == id) {
                Ok(id.to_string())
            } else {
                Err("batchItemFailures has an itemIdentifier that is not of a message in the batch")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed(payload: &str) -> Result<Vec<String>, &'static str> {
        let records = [json!({"messageId": "a"}), json!({"messageId": "b"})];
        let outcome = InvocationOutcome::success(payload.to_string().into(), Vec::new());
        failed_messages(&records, &outcome, true).map(|ids| {
            let mut ids: Vec<_> = ids.into_iter().collect();
            ids.sort();
            ids
        })
    }

    /// The success and failure conditions of the Lambda developer guide,
    /// "Handling errors for an SQS event source".
    #[test]
    fn batch_responses_are_read_as_lambda_does() {
        for success in [
            "",
            "null",
            "{}",
            r#"{"batchItemFailures":[]}"#,
            r#"{"batchItemFailures":null}"#,
        ] {
            assert_eq!(failed(success), Ok(vec![]), "{success}");
        }
        for failure in [
            "{",
            r#"{"batchItemFailures":[{"itemIdentifier":""}]}"#,
            r#"{"batchItemFailures":[{"itemIdentifier":null}]}"#,
            r#"{"batchItemFailures":[{"id":"a"}]}"#,
            r#"{"batchItemFailures":[{"itemIdentifier":"a"},{"itemIdentifier":"c"}]}"#,
        ] {
            assert!(failed(failure).is_err(), "{failure}");
        }
        assert_eq!(
            failed(r#"{"batchItemFailures":[{"itemIdentifier":"b"}]}"#),
            Ok(vec!["b".to_string()])
        );
    }

    #[test]
    fn records_are_split_at_the_payload_quota() {
        let records: Records = (0..4)
            .map(|i| json!({"messageId": i.to_string(), "body": "x".repeat(2 * 1024 * 1024)}))
            .collect();
        let parts = split_records(records.clone());
        assert_eq!(parts.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
        assert_eq!(parts.concat(), records);
        for part in parts {
            assert!(json!({ "Records": part }).to_string().len() <= MAX_EVENT_BYTES);
        }
        assert!(split_records(Vec::new()).is_empty());
    }

    #[test]
    fn only_queue_arns_are_polled() {
        assert!(is_sqs("arn:aws:sqs:us-east-1:123456789012:q"));
        assert!(!is_sqs("arn:aws:kinesis:us-east-1:123456789012:stream/s"));
        assert!(!is_sqs("arn:aws:sqs:evil.example/:123456789012:q"));
        assert!(!is_sqs("q"));
    }
}
