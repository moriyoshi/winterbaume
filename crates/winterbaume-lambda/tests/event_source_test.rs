//! SQS event source mappings that poll their queue ( issue #103 ).
//!
//! The queue is that of the SQS service in the same mock environment; a
//! scripted [`LambdaExecutor`] stands in for a microVM.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aws_sdk_lambda::config::BehaviorVersion;
use aws_sdk_lambda::error::ProvideErrorMetadata;
use aws_sdk_lambda::operation::create_event_source_mapping::builders::CreateEventSourceMappingFluentBuilder;
use aws_sdk_lambda::primitives::Blob;
use aws_sdk_lambda::types::{FunctionCode, FunctionResponseType, Runtime, ScalingConfig};
use aws_sdk_sqs::types::{MessageAttributeValue, QueueAttributeName};
use bytes::Bytes;
use serde_json::{Value, json};
use winterbaume_core::{DispatcherHandle, MockAws, StatefulService as _};
use winterbaume_lambda::execution::BoxFuture;
use winterbaume_lambda::{
    FunctionTarget, InvocationOutcome, InvokeRequest, LambdaExecutor, LambdaService, StubReason,
};
use winterbaume_sqs::SqsService;

const REGION: &str = "ap-northeast-1";
const ACCOUNT: &str = "123456789012";
const ROLE: &str = "arn:aws:iam::123456789012:role/role";
/// Long enough for a poller to have taken a message it should not take.
const QUIET: Duration = Duration::from_millis(600);

#[derive(Debug, Clone)]
struct Call {
    version: String,
    invoked_arn: String,
    event: Value,
}

impl Call {
    fn bodies(&self) -> Vec<&str> {
        self.event["Records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["body"].as_str().unwrap())
            .collect()
    }
}

type Handler = Box<dyn Fn(Value) -> BoxFuture<'static, Result<Value, Value>> + Send + Sync>;

struct Scripted {
    handler: Handler,
    calls: Arc<Mutex<Vec<Call>>>,
    broken: Arc<AtomicBool>,
}

impl LambdaExecutor for Scripted {
    fn prepare<'a>(&'a self, _: &'a FunctionTarget) -> BoxFuture<'a, Result<(), StubReason>> {
        let broken = self.broken.load(Ordering::SeqCst);
        Box::pin(async move {
            if broken {
                Err(StubReason::VmUnavailable)
            } else {
                Ok(())
            }
        })
    }

    fn invoke<'a>(
        &'a self,
        target: FunctionTarget,
        request: InvokeRequest,
    ) -> BoxFuture<'a, Result<InvocationOutcome, StubReason>> {
        Box::pin(async move {
            let event: Value = serde_json::from_slice(&request.payload).unwrap();
            self.calls.lock().unwrap().push(Call {
                version: target.function_version,
                invoked_arn: request.invoked_function_arn,
                event: event.clone(),
            });
            Ok(match (self.handler)(event).await {
                Ok(value) => InvocationOutcome::success(Bytes::from(value.to_string()), Vec::new()),
                Err(value) => {
                    InvocationOutcome::unhandled(Bytes::from(value.to_string()), Vec::new())
                }
            })
        })
    }
}

struct Env {
    service: Arc<LambdaService>,
    lambda: aws_sdk_lambda::Client,
    sqs: aws_sdk_sqs::Client,
    calls: Arc<Mutex<Vec<Call>>>,
    broken: Arc<AtomicBool>,
}

impl Env {
    /// An environment with the function `worker`, which does what `handler`
    /// does with its event.
    async fn new<F>(handler: impl Fn(Value) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<Value, Value>> + Send + 'static,
    {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let broken = Arc::new(AtomicBool::new(false));
        let executor = Scripted {
            handler: Box::new(move |event| Box::pin(handler(event))),
            calls: calls.clone(),
            broken: broken.clone(),
        };
        Self::with(
            LambdaService::new().with_code_execution(Arc::new(executor)),
            calls,
            broken,
        )
        .await
    }

    async fn with(
        service: LambdaService,
        calls: Arc<Mutex<Vec<Call>>>,
        broken: Arc<AtomicBool>,
    ) -> Self {
        let services = DispatcherHandle::new();
        let service = Arc::new(service.with_event_sources(services.clone()));
        let mock = MockAws::builder()
            .with_service(service.clone())
            .with_service(SqsService::new())
            .build();
        assert!(services.connect(mock.dispatcher()));
        let config = aws_config::defaults(BehaviorVersion::latest())
            .http_client(mock.http_client())
            .credentials_provider(mock.credentials_provider())
            .region(aws_config::Region::new(REGION))
            .load()
            .await;
        let env = Self {
            service,
            lambda: aws_sdk_lambda::Client::new(&config),
            sqs: aws_sdk_sqs::Client::new(&config),
            calls,
            broken,
        };
        env.lambda
            .create_function()
            .function_name("worker")
            .runtime(Runtime::Nodejs22x)
            .handler("index.handler")
            .role(ROLE)
            .code(FunctionCode::builder().zip_file(Blob::new("zip")).build())
            .send()
            .await
            .unwrap();
        env
    }

    async fn queue(&self, name: &str, attributes: &[(QueueAttributeName, &str)]) -> String {
        let mut create = self.sqs.create_queue().queue_name(name);
        for (key, value) in attributes {
            create = create.attributes(key.clone(), *value);
        }
        create.send().await.unwrap().queue_url.unwrap()
    }

    fn mapping(&self, queue: &str) -> CreateEventSourceMappingFluentBuilder {
        self.lambda
            .create_event_source_mapping()
            .function_name("worker")
            .event_source_arn(arn(queue))
    }

    async fn map(&self, queue: &str) -> String {
        self.mapping(queue).send().await.unwrap().uuid.unwrap()
    }

    async fn send(&self, url: &str, body: &str) {
        let mut send = self.sqs.send_message().queue_url(url).message_body(body);
        if url.ends_with(".fifo") {
            send = send
                .message_group_id("group")
                .message_deduplication_id(body);
        }
        send.send().await.unwrap();
    }

    /// The messages a queue holds: available, and in flight.
    async fn counts(&self, url: &str) -> (usize, usize) {
        let attributes = self
            .sqs
            .get_queue_attributes()
            .queue_url(url)
            .attribute_names(QueueAttributeName::All)
            .send()
            .await
            .unwrap()
            .attributes
            .unwrap();
        let count = |name| attributes[&name].parse().unwrap();
        (
            count(QueueAttributeName::ApproximateNumberOfMessages),
            count(QueueAttributeName::ApproximateNumberOfMessagesNotVisible),
        )
    }

    async fn until_empty(&self, url: &str) {
        until("the queue is empty", async || {
            self.counts(url).await == (0, 0)
        })
        .await;
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    /// Every body received, in order.
    fn bodies(&self) -> Vec<String> {
        self.calls()
            .iter()
            .flat_map(|c| c.bodies().into_iter().map(String::from).collect::<Vec<_>>())
            .collect()
    }
}

fn arn(queue: &str) -> String {
    format!("arn:aws:sqs:{REGION}:{ACCOUNT}:{queue}")
}

async fn until(what: &str, mut condition: impl AsyncFnMut() -> bool) {
    let started = Instant::now();
    while !condition().await {
        assert!(started.elapsed() < Duration::from_secs(20), "never: {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn a_message_reaches_the_function_and_is_deleted() {
    let env = Env::new(|_| async { Ok(json!("done")) }).await;
    let url = env.queue("q", &[]).await;
    let created = env.mapping("q").send().await.unwrap();
    assert_eq!(created.batch_size(), Some(10), "the default for SQS");
    env.sqs
        .send_message()
        .queue_url(&url)
        .message_body("hello")
        .message_attributes(
            "kind",
            MessageAttributeValue::builder()
                .data_type("String")
                .string_value("greeting")
                .build()
                .unwrap(),
        )
        .send()
        .await
        .unwrap();
    env.until_empty(&url).await;

    let calls = env.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].invoked_arn,
        format!("arn:aws:lambda:{REGION}:{ACCOUNT}:function:worker")
    );
    let record = &calls[0].event["Records"][0];
    assert_eq!(record["body"], "hello");
    assert_eq!(record["md5OfBody"], "5d41402abc4b2a76b9719d911017c592");
    assert_eq!(record["eventSource"], "aws:sqs");
    assert_eq!(record["eventSourceARN"], arn("q"));
    assert_eq!(record["awsRegion"], REGION);
    assert_eq!(record["attributes"]["ApproximateReceiveCount"], "1");
    assert!(record["attributes"]["SentTimestamp"].is_string());
    assert!(!record["messageId"].as_str().unwrap().is_empty());
    assert!(!record["receiptHandle"].as_str().unwrap().is_empty());
    assert_eq!(
        record["messageAttributes"],
        json!({"kind": {
            "stringValue": "greeting",
            "stringListValues": [],
            "binaryListValues": [],
            "dataType": "String",
        }})
    );
}

#[tokio::test]
async fn a_failing_function_sends_its_message_to_the_dead_letter_queue() {
    let env = Env::new(|_| async { Err(json!({"errorType": "Error"})) }).await;
    let dead = env.queue("dead", &[]).await;
    let policy = json!({"deadLetterTargetArn": arn("dead"), "maxReceiveCount": 2}).to_string();
    let url = env
        .queue(
            "q",
            &[
                (QueueAttributeName::VisibilityTimeout, "1"),
                (QueueAttributeName::RedrivePolicy, &policy),
            ],
        )
        .await;
    env.map("q").await;
    env.send(&url, "poison").await;
    until("the message is dead", async || {
        env.counts(&dead).await.0 == 1
    })
    .await;
    assert_eq!(env.bodies(), ["poison", "poison"]);
    assert_eq!(env.counts(&url).await, (0, 0));
}

#[tokio::test]
async fn only_reported_failures_stay_in_the_queue() {
    // Fails "bad" the first time it sees it.
    let seen = Arc::new(AtomicUsize::new(0));
    let env = Env::new(move |event| {
        let seen = seen.clone();
        async move {
            let failures: Vec<Value> = event["Records"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["body"] == "bad" && seen.fetch_add(1, Ordering::SeqCst) == 0)
                .map(|r| json!({"itemIdentifier": r["messageId"]}))
                .collect();
            Ok(json!({ "batchItemFailures": failures }))
        }
    })
    .await;
    let url = env
        .queue("q", &[(QueueAttributeName::VisibilityTimeout, "2")])
        .await;
    for body in ["good", "bad", "fine"] {
        env.send(&url, body).await;
    }
    env.mapping("q")
        .function_response_types(FunctionResponseType::ReportBatchItemFailures)
        .send()
        .await
        .unwrap();
    until("the others are deleted", async || {
        env.counts(&url).await == (0, 1)
    })
    .await;
    env.until_empty(&url).await;
    assert_eq!(env.bodies(), ["good", "bad", "fine", "bad"]);
}

#[tokio::test]
async fn a_disabled_or_deleted_mapping_leaves_the_queue_alone() {
    let env = Env::new(|_| async { Ok(Value::Null) }).await;
    let url = env.queue("q", &[]).await;
    let uuid = env.map("q").await;
    env.send(&url, "1").await;
    env.until_empty(&url).await;

    let enable = |enabled| {
        env.lambda
            .update_event_source_mapping()
            .uuid(&uuid)
            .enabled(enabled)
            .send()
    };
    enable(false).await.unwrap();
    env.send(&url, "2").await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(env.counts(&url).await, (1, 0));

    enable(true).await.unwrap();
    env.until_empty(&url).await;

    env.lambda
        .delete_event_source_mapping()
        .uuid(&uuid)
        .send()
        .await
        .unwrap();
    env.send(&url, "3").await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(env.counts(&url).await, (1, 0));
    assert_eq!(env.bodies(), ["1", "2"]);
}

#[tokio::test]
async fn a_function_that_cannot_run_does_not_use_up_its_messages() {
    let env = Env::new(|_| async { Ok(Value::Null) }).await;
    env.broken.store(true, Ordering::SeqCst);
    let url = env.queue("q", &[]).await;
    env.map("q").await;
    env.send(&url, "kept").await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(env.counts(&url).await, (1, 0));
    assert!(env.calls().is_empty());

    env.broken.store(false, Ordering::SeqCst);
    env.until_empty(&url).await;
    let calls = env.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].event["Records"][0]["attributes"]["ApproximateReceiveCount"],
        "1"
    );
}

#[tokio::test]
async fn nothing_is_polled_without_code_execution() {
    let env = Env::with(LambdaService::new(), Arc::default(), Arc::default()).await;
    let url = env.queue("q", &[]).await;
    env.map("q").await;
    env.send(&url, "kept").await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(env.counts(&url).await, (1, 0));
}

#[tokio::test]
async fn a_message_group_keeps_its_order_across_a_retry() {
    let failed = Arc::new(AtomicBool::new(false));
    let env = Env::new(move |_| {
        let first = !failed.swap(true, Ordering::SeqCst);
        async move {
            if first {
                Err(json!({}))
            } else {
                Ok(Value::Null)
            }
        }
    })
    .await;
    let url = env
        .queue(
            "q.fifo",
            &[
                (QueueAttributeName::FifoQueue, "true"),
                (QueueAttributeName::VisibilityTimeout, "1"),
            ],
        )
        .await;
    for body in ["1", "2", "3"] {
        env.send(&url, body).await;
    }
    env.mapping("q.fifo").batch_size(1).send().await.unwrap();
    env.until_empty(&url).await;
    assert_eq!(env.bodies(), ["1", "1", "2", "3"]);
    let attributes = &env.calls()[0].event["Records"][0]["attributes"];
    assert_eq!(attributes["MessageGroupId"], "group");
    assert_eq!(attributes["MessageDeduplicationId"], "1");
    assert!(attributes["SequenceNumber"].is_string());
}

#[tokio::test]
async fn a_batch_window_gathers_messages() {
    let env = Env::new(|_| async { Ok(Value::Null) }).await;
    let url = env.queue("q", &[]).await;
    env.mapping("q")
        .batch_size(12)
        .maximum_batching_window_in_seconds(10)
        .send()
        .await
        .unwrap();
    let started = Instant::now();
    for i in 0..12 {
        env.send(&url, &i.to_string()).await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    env.until_empty(&url).await;
    let calls = env.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].bodies().len(), 12);
    // A full batch does not wait for the end of its window.
    assert!(started.elapsed() < Duration::from_secs(9));
}

#[tokio::test]
async fn maximum_concurrency_is_kept() {
    let (now, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let peak = most.clone();
    let env = Env::new(move |_| {
        let (now, most) = (now.clone(), most.clone());
        async move {
            most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(100)).await;
            now.fetch_sub(1, Ordering::SeqCst);
            Ok(Value::Null)
        }
    })
    .await;
    let url = env.queue("q", &[]).await;
    for i in 0..8 {
        env.send(&url, &i.to_string()).await;
    }
    env.mapping("q")
        .batch_size(1)
        .scaling_config(ScalingConfig::builder().maximum_concurrency(2).build())
        .send()
        .await
        .unwrap();
    env.until_empty(&url).await;
    assert_eq!(env.calls().len(), 8);
    assert_eq!(peak.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_mapping_of_an_alias_runs_the_version_behind_it() {
    let env = Env::new(|_| async { Ok(Value::Null) }).await;
    let url = env.queue("q", &[]).await;
    let error = env
        .mapping("q")
        .function_name("worker:PROD")
        .send()
        .await
        .unwrap_err();
    assert_eq!(error.code(), Some("ResourceNotFoundException"));

    env.lambda
        .publish_version()
        .function_name("worker")
        .send()
        .await
        .unwrap();
    env.lambda
        .create_alias()
        .function_name("worker")
        .name("PROD")
        .function_version("1")
        .send()
        .await
        .unwrap();
    let alias = format!("arn:aws:lambda:{REGION}:{ACCOUNT}:function:worker:PROD");
    let created = env
        .mapping("q")
        .function_name("worker:PROD")
        .send()
        .await
        .unwrap();
    assert_eq!(created.function_arn(), Some(alias.as_str()));
    env.send(&url, "x").await;
    env.until_empty(&url).await;
    let calls = env.calls();
    assert_eq!(
        (calls[0].version.as_str(), &calls[0].invoked_arn),
        ("1", &alias)
    );
}

#[tokio::test]
async fn restored_mappings_are_polled() {
    let env = Env::new(|_| async { Ok(Value::Null) }).await;
    let url = env.queue("q", &[]).await;
    let uuid = env.map("q").await;
    let view = env.service.snapshot(ACCOUNT, REGION).await;
    env.lambda
        .delete_event_source_mapping()
        .uuid(&uuid)
        .send()
        .await
        .unwrap();
    // Until the poller has gone, so that only `restore` can start one.
    tokio::time::sleep(QUIET).await;
    env.send(&url, "x").await;
    env.service.restore(ACCOUNT, REGION, view).await.unwrap();
    env.until_empty(&url).await;
    assert_eq!(env.bodies(), ["x"]);
}
