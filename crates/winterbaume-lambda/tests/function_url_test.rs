//! Requests to function URLs ( issue #102 ).
//!
//! They are sent through the dispatcher of the mock environment, as the
//! server does with requests that name the URL in their `Host`; a scripted
//! [`LambdaExecutor`] stands in for a microVM.

use std::sync::{Arc, Mutex};

use aws_sdk_lambda::Client;
use aws_sdk_lambda::config::BehaviorVersion;
use aws_sdk_lambda::error::ProvideErrorMetadata;
use aws_sdk_lambda::primitives::Blob;
use aws_sdk_lambda::types::{Cors, FunctionCode, FunctionUrlAuthType, InvokeMode, Runtime};
use bytes::Bytes;
use serde_json::{Value, json};
use winterbaume_core::{MockAws, MockRequest, MockResponse, RequestDispatcher};
use winterbaume_lambda::execution::BoxFuture;
use winterbaume_lambda::{
    FunctionTarget, InvocationOutcome, InvokeRequest, LambdaExecutor, LambdaService, StubReason,
};

const REGION: &str = "eu-west-1";
const EXECUTION: &str = "x-winterbaume-lambda-execution";

#[derive(Debug, Clone)]
struct Call {
    version: String,
    request: InvokeRequest,
}

impl Call {
    fn event(&self) -> Value {
        serde_json::from_slice(&self.request.payload).unwrap()
    }
}

struct Scripted {
    result: Result<Value, Value>,
    calls: Arc<Mutex<Vec<Call>>>,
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
        self.calls.lock().unwrap().push(Call {
            version: target.function_version,
            request,
        });
        let outcome = match &self.result {
            Ok(value) => InvocationOutcome::success(Bytes::from(value.to_string()), Vec::new()),
            Err(value) => InvocationOutcome::unhandled(Bytes::from(value.to_string()), Vec::new()),
        };
        Box::pin(async { Ok(outcome) })
    }
}

struct Env {
    lambda: Client,
    dispatcher: Arc<dyn RequestDispatcher>,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Env {
    /// An environment with the function `web`, which returns `result`.
    async fn new(result: Result<Value, Value>) -> Self {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let executor = Scripted {
            result,
            calls: calls.clone(),
        };
        let service = LambdaService::new().with_code_execution(Arc::new(executor));
        Self::with(service, calls).await
    }

    async fn with(service: LambdaService, calls: Arc<Mutex<Vec<Call>>>) -> Self {
        let mock = MockAws::builder().with_service(service).build();
        let config = aws_config::defaults(BehaviorVersion::latest())
            .http_client(mock.http_client())
            .credentials_provider(mock.credentials_provider())
            .region(aws_config::Region::new(REGION))
            .load()
            .await;
        let lambda = Client::new(&config);
        lambda
            .create_function()
            .function_name("web")
            .runtime(Runtime::Nodejs22x)
            .handler("index.handler")
            .role("arn:aws:iam::123456789012:role/role")
            .code(FunctionCode::builder().zip_file(Blob::new("zip")).build())
            .send()
            .await
            .unwrap();
        Self {
            lambda,
            dispatcher: mock.dispatcher(),
            calls,
        }
    }

    /// The host of a new URL of `web` that everybody may use.
    async fn public_url(&self) -> String {
        self.allow("lambda:InvokeFunctionUrl").await;
        self.allow("lambda:InvokeFunction").await;
        self.url(FunctionUrlAuthType::None).await
    }

    async fn allow(&self, action: &str) {
        let url_action = action.ends_with("Url");
        self.lambda
            .add_permission()
            .function_name("web")
            .statement_id(action.replace(':', "-"))
            .action(action)
            .principal("*")
            .set_function_url_auth_type(url_action.then_some(FunctionUrlAuthType::None))
            .set_invoked_via_function_url((!url_action).then_some(true))
            .send()
            .await
            .unwrap();
    }

    async fn url(&self, auth_type: FunctionUrlAuthType) -> String {
        let created = self
            .lambda
            .create_function_url_config()
            .function_name("web")
            .auth_type(auth_type)
            .send()
            .await
            .unwrap();
        host(created.function_url())
    }

    async fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(&'static str, &str)],
        body: impl Into<Bytes>,
    ) -> MockResponse {
        let mut map = http::HeaderMap::new();
        for (name, value) in headers {
            map.append(*name, value.parse().unwrap());
        }
        self.dispatcher
            .dispatch(MockRequest {
                method: method.to_string(),
                uri: format!("https://{url}"),
                headers: map,
                body: body.into(),
            })
            .await
    }

    async fn get(&self, url: &str) -> MockResponse {
        self.request("GET", url, &[], "").await
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
}

fn host(url: &str) -> String {
    url.trim_start_matches("https://")
        .trim_end_matches('/')
        .to_string()
}

fn text(response: &MockResponse) -> &str {
    std::str::from_utf8(&response.body).unwrap()
}

#[tokio::test]
async fn a_request_becomes_an_event_of_payload_format_2() {
    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.public_url().await;
    let response = env
        .request(
            "POST",
            &format!("{url}/my/a%20path?p=1&p=2&q=x%20y+z&empty"),
            &[
                ("content-type", "application/json; charset=utf-8"),
                ("cookie", "a=1; b=2"),
                ("x-many", "1"),
                ("x-many", "2"),
                ("user-agent", "agent"),
                ("x-forwarded-for", "192.0.2.7"),
            ],
            r#"{"hello":"world"}"#,
        )
        .await;
    assert_eq!(response.status, 200);
    assert_eq!(response.headers[EXECUTION], "executed");

    let calls = env.calls();
    let event = calls[0].event();
    assert_eq!(event["version"], "2.0");
    assert_eq!(event["routeKey"], "$default");
    assert_eq!(event["rawPath"], "/my/a%20path");
    assert_eq!(event["rawQueryString"], "p=1&p=2&q=x%20y+z&empty");
    assert_eq!(
        event["queryStringParameters"],
        json!({"p": "1,2", "q": "x y z", "empty": ""})
    );
    assert_eq!(event["cookies"], json!(["a=1", "b=2"]));
    assert_eq!(event["headers"]["x-many"], "1,2");
    assert_eq!(event["headers"]["host"], url);
    assert_eq!(event["body"], r#"{"hello":"world"}"#);
    assert_eq!(event["isBase64Encoded"], false);
    let context = &event["requestContext"];
    let id = url.split('.').next().unwrap();
    assert_eq!(context["accountId"], "123456789012");
    assert_eq!(context["apiId"], id);
    assert_eq!(context["domainName"], url);
    assert_eq!(context["domainPrefix"], id);
    assert_eq!(context["authorizer"], Value::Null);
    assert_eq!(context["requestId"], calls[0].request.request_id);
    assert_eq!(
        response.headers["x-amzn-requestid"],
        calls[0].request.request_id
    );
    assert_eq!(
        context["http"],
        json!({
            "method": "POST",
            "path": "/my/a%20path",
            "protocol": "HTTP/1.1",
            "sourceIp": "192.0.2.7",
            "userAgent": "agent",
        })
    );
    assert!(context["timeEpoch"].is_i64());
}

#[tokio::test]
async fn a_binary_body_is_base64_encoded_and_an_absent_one_left_out() {
    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.public_url().await;
    env.request(
        "PUT",
        &url,
        &[("content-type", "application/octet-stream")],
        vec![0u8, 255],
    )
    .await;
    env.get(&url).await;
    let calls = env.calls();
    let event = calls[0].event();
    assert_eq!(event["body"], "AP8=");
    assert_eq!(event["isBase64Encoded"], true);
    let event = calls[1].event();
    assert_eq!(event["rawPath"], "/");
    assert!(event.get("body").is_none());
    assert!(event.get("queryStringParameters").is_none());
    assert!(event.get("cookies").is_none());
}

#[tokio::test]
async fn a_response_object_is_mapped_to_http() {
    let env = Env::new(Ok(json!({
        "statusCode": 201,
        "headers": {"Content-Type": "text/plain", "X-Number": 7, "Content-Length": "999"},
        "cookies": ["a=1; Path=/", "b=2"],
        "body": "aGk=",
        "isBase64Encoded": true,
    })))
    .await;
    let url = env.public_url().await;
    let response = env.get(&url).await;
    assert_eq!(response.status, 201);
    assert_eq!(text(&response), "hi");
    assert_eq!(response.headers["content-type"], "text/plain");
    assert_eq!(response.headers["x-number"], "7");
    assert!(!response.headers.contains_key("content-length"));
    let cookies: Vec<_> = response.headers.get_all("set-cookie").iter().collect();
    assert_eq!(cookies, ["a=1; Path=/", "b=2"]);
}

#[tokio::test]
async fn a_result_without_a_status_code_is_the_body() {
    for result in [json!("Hello, world!"), json!({"message": "Hello, world!"})] {
        let env = Env::new(Ok(result.clone())).await;
        let url = env.public_url().await;
        let response = env.get(&url).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.headers["content-type"], "application/json");
        assert_eq!(text(&response), result.to_string());
    }
}

#[tokio::test]
async fn a_failing_function_or_an_unusable_response_is_a_502() {
    for result in [
        Err(json!({"errorType": "Error", "errorMessage": "secret"})),
        Ok(json!({"statusCode": 99})),
        Ok(json!({"statusCode": 200, "body": "?", "isBase64Encoded": true})),
    ] {
        let env = Env::new(result).await;
        let url = env.public_url().await;
        let response = env.get(&url).await;
        assert_eq!(response.status, 502);
        assert_eq!(text(&response), "Internal Server Error");
        assert_eq!(response.headers[EXECUTION], "executed");
    }
}

#[tokio::test]
async fn a_public_url_needs_both_permissions() {
    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.url(FunctionUrlAuthType::None).await;
    assert_eq!(env.get(&url).await.status, 403);
    env.allow("lambda:InvokeFunctionUrl").await;
    assert_eq!(env.get(&url).await.status, 403);
    assert!(env.calls().is_empty());
    env.allow("lambda:InvokeFunction").await;
    assert_eq!(env.get(&url).await.status, 200);
}

#[tokio::test]
async fn an_iam_url_needs_a_signed_request() {
    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.url(FunctionUrlAuthType::AwsIam).await;
    assert_eq!(env.get(&url).await.status, 403);
    let response = env
        .request(
            "GET",
            &url,
            &[(
                "authorization",
                "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20261227/eu-west-1/lambda/aws4_request, \
                 SignedHeaders=host, Signature=abc",
            )],
            "",
        )
        .await;
    assert_eq!(response.status, 200);
    let event = env.calls()[0].event();
    assert_eq!(
        event["requestContext"]["authorizer"]["iam"]["accessKey"],
        "AKIDEXAMPLE"
    );
}

#[tokio::test]
async fn cors_settings_are_applied() {
    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.public_url().await;
    env.lambda
        .update_function_url_config()
        .function_name("web")
        .cors(
            Cors::builder()
                .allow_origins("https://example.com")
                .allow_methods("GET")
                .allow_methods("PUT")
                .allow_headers("x-custom")
                .expose_headers("date")
                .allow_credentials(true)
                .max_age(300)
                .build(),
        )
        .send()
        .await
        .unwrap();
    let preflight = |origin| {
        let headers = [("origin", origin), ("access-control-request-method", "PUT")];
        let (env, url) = (&env, &url);
        async move { env.request("OPTIONS", url, &headers, "").await }
    };
    let response = preflight("https://example.com").await;
    assert_eq!(response.status, 200);
    let header = |name: &str| response.headers[name].to_str().unwrap();
    assert_eq!(header("access-control-allow-origin"), "https://example.com");
    assert_eq!(header("access-control-allow-methods"), "GET,PUT");
    assert_eq!(header("access-control-allow-headers"), "x-custom");
    assert_eq!(header("access-control-allow-credentials"), "true");
    assert_eq!(header("access-control-max-age"), "300");
    let refused = preflight("https://other.example").await;
    assert!(!refused.headers.contains_key("access-control-allow-origin"));
    assert!(
        env.calls().is_empty(),
        "a preflight does not run the function"
    );

    let response = env
        .request("GET", &url, &[("origin", "https://example.com")], "")
        .await;
    assert_eq!(text(&response), r#""ok""#);
    assert_eq!(
        response.headers["access-control-allow-origin"],
        "https://example.com"
    );
    assert_eq!(response.headers["access-control-expose-headers"], "date");
}

#[tokio::test]
async fn an_alias_has_a_url_of_its_own() {
    let env = Env::new(Ok(json!("ok"))).await;
    let latest = env.public_url().await;
    let create = |qualifier: &'static str| {
        env.lambda
            .create_function_url_config()
            .function_name("web")
            .qualifier(qualifier)
            .auth_type(FunctionUrlAuthType::None)
            .send()
    };
    let error = create("prod").await.unwrap_err();
    assert_eq!(error.code(), Some("ResourceNotFoundException"));
    env.lambda
        .publish_version()
        .function_name("web")
        .send()
        .await
        .unwrap();
    env.lambda
        .create_alias()
        .function_name("web")
        .name("prod")
        .function_version("1")
        .send()
        .await
        .unwrap();
    assert!(create("1").await.is_err(), "a version cannot have a URL");
    let created = create("prod").await.unwrap();
    assert!(created.function_arn().ends_with(":function:web:prod"));
    let prod = host(created.function_url());
    assert_ne!(prod, latest);

    env.get(&latest).await;
    env.get(&prod).await;
    let calls = env.calls();
    assert_eq!(calls[0].version, "$LATEST");
    assert_eq!(calls[1].version, "1");
    assert!(calls[1].request.invoked_function_arn.ends_with(":web:prod"));

    env.lambda
        .delete_function_url_config()
        .function_name("web")
        .qualifier("prod")
        .send()
        .await
        .unwrap();
    assert_eq!(env.get(&prod).await.status, 404);
    assert_eq!(env.get(&latest).await.status, 200);
}

#[tokio::test]
async fn urls_are_listed_per_function() {
    let env = Env::new(Ok(json!("ok"))).await;
    env.public_url().await;
    let count = async |name: &str| {
        env.lambda
            .list_function_url_configs()
            .function_name(name)
            .send()
            .await
            .unwrap()
            .function_url_configs()
            .len()
    };
    assert_eq!(count("web").await, 1);
    assert_eq!(count("other").await, 0);
}

#[tokio::test]
async fn what_is_not_run_is_not_a_success() {
    let env = Env::with(LambdaService::new(), Arc::default()).await;
    let url = env.public_url().await;
    let response = env.get(&url).await;
    assert_eq!(response.status, 501);
    assert_eq!(response.headers[EXECUTION], "stub");
    assert_eq!(
        response.headers["x-winterbaume-lambda-stub-reason"],
        "execution-disabled"
    );

    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.public_url().await;
    let unknown = format!("0{url}");
    assert_eq!(env.get(&unknown).await.status, 404);
    env.lambda
        .update_function_url_config()
        .function_name("web")
        .invoke_mode(InvokeMode::ResponseStream)
        .send()
        .await
        .unwrap();
    let response = env.get(&url).await;
    assert_eq!(response.status, 501);
    assert_eq!(
        response.headers["x-winterbaume-lambda-stub-reason"],
        "response-stream-unsupported"
    );
    env.lambda
        .put_function_concurrency()
        .function_name("web")
        .reserved_concurrent_executions(0)
        .send()
        .await
        .unwrap();
    assert_eq!(env.get(&url).await.status, 429);
    assert!(env.calls().is_empty());
}

#[tokio::test]
async fn a_localhost_name_reaches_the_url_too() {
    let env = Env::new(Ok(json!("ok"))).await;
    let url = env.public_url().await;
    let local = url.replace(".on.aws", ".localhost:4566");
    assert_eq!(env.get(&local).await.status, 200);
}
