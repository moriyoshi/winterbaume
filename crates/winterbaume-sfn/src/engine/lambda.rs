//! The Lambda integrations: `lambda:invoke` and bare function ARNs.
//!
//! Functions are invoked through the services' dispatcher, as an AWS SDK
//! would, so nothing here depends on the Lambda crate.

use serde_json::{Map, Value, json};
use winterbaume_core::{DispatcherHandle, MockRequest, MockResponse};
use winterbaume_sfn_asl_eval::runtime_error::{StateError, TASK_FAILED};

/// Response headers of `winterbaume-lambda`, which marks answers that did
/// not come from the function's code.
const EXECUTION_HEADER: &str = "x-winterbaume-lambda-execution";
const STUB_REASON_HEADER: &str = "x-winterbaume-lambda-stub-reason";

/// One `Invoke` request.
#[derive(Debug)]
pub(super) struct Invocation {
    function: String,
    qualifier: Option<String>,
    region: String,
    /// `X-Amz-*` header names and values.
    headers: Vec<(&'static str, String)>,
    payload: Option<Value>,
}

/// Split a function name or ARN into the region an ARN names, the name, and
/// the qualifier.
fn split_function(function: &str) -> (Option<&str>, &str, Option<&str>) {
    let region = function
        .strip_prefix("arn:")
        .and_then(|_| function.split(':').nth(3))
        .filter(|r| !r.is_empty());
    let name = function
        .split_once(":function:")
        .map_or(function, |(_, name)| name);
    match name.split_once(':') {
        Some((name, qualifier)) => (region, name, Some(qualifier)),
        None => (region, name, None),
    }
}

impl Invocation {
    /// A Task whose `Resource` is the function's ARN.
    pub fn direct(function: &str, default_region: &str, input: Value) -> Self {
        let (region, name, qualifier) = split_function(function);
        Self {
            function: name.to_string(),
            qualifier: qualifier.map(String::from),
            region: region.unwrap_or(default_region).to_string(),
            headers: Vec::new(),
            payload: Some(input),
        }
    }

    /// A Task whose `Resource` is `lambda:invoke`.
    pub fn from_arguments(arguments: &Value, default_region: &str) -> Result<Self, StateError> {
        let fields = arguments.as_object().ok_or_else(|| {
            StateError::runtime("The arguments of lambda:invoke must be an object")
        })?;
        let mut invocation = Self {
            function: String::new(),
            qualifier: None,
            region: default_region.to_string(),
            headers: Vec::new(),
            payload: None,
        };
        for (name, value) in fields {
            let text = || {
                value.as_str().map(String::from).ok_or_else(|| {
                    StateError::runtime(format!(
                        "The field '{name}' of lambda:invoke must be a string"
                    ))
                })
            };
            match name.as_str() {
                "FunctionName" => {
                    let function = text()?;
                    let (region, function, qualifier) = split_function(&function);
                    invocation.function = function.to_string();
                    if let Some(region) = region {
                        invocation.region = region.to_string();
                    }
                    if let Some(qualifier) = qualifier {
                        invocation.qualifier = Some(qualifier.to_string());
                    }
                }
                "Qualifier" => {
                    let qualifier = text()?;
                    invocation.qualifier.get_or_insert(qualifier);
                }
                "InvocationType" => invocation.headers.push(("x-amz-invocation-type", text()?)),
                "LogType" => invocation.headers.push(("x-amz-log-type", text()?)),
                "ClientContext" => invocation.headers.push(("x-amz-client-context", text()?)),
                "Payload" => invocation.payload = Some(value.clone()),
                _ => {
                    return Err(StateError::runtime(format!(
                        "The field '{name}' is not supported by Step Functions"
                    )));
                }
            }
        }
        if invocation.function.is_empty() {
            return Err(StateError::runtime(
                "The field 'FunctionName' is required but was missing",
            ));
        }
        Ok(invocation)
    }

    fn request(&self) -> Result<MockRequest, StateError> {
        let encode = |text: &str| -> String {
            text.bytes()
                .map(|b| match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        char::from(b).to_string()
                    }
                    _ => format!("%{b:02X}"),
                })
                .collect()
        };
        if !self
            .region
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(StateError::runtime(format!(
                "'{}' is not a region",
                self.region
            )));
        }
        let mut uri = format!(
            "https://lambda.{}.amazonaws.com/2015-03-31/functions/{}/invocations",
            self.region,
            encode(&self.function)
        );
        if let Some(qualifier) = &self.qualifier {
            uri.push_str("?Qualifier=");
            uri.push_str(&encode(qualifier));
        }
        let mut headers = http::HeaderMap::new();
        headers.insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/json"),
        );
        for (name, value) in &self.headers {
            let value = value.parse().map_err(|_| {
                StateError::runtime(format!("'{value}' cannot be sent as the header {name}"))
            })?;
            headers.insert(*name, value);
        }
        Ok(MockRequest {
            method: "POST".to_string(),
            uri,
            headers,
            body: self
                .payload
                .as_ref()
                .map(|p| p.to_string().into())
                .unwrap_or_default(),
        })
    }

    /// Invoke the function: the result of `lambda:invoke`.
    ///
    /// The call runs as a task of its own.  When the returned future is
    /// dropped, because the state timed out or the execution was stopped,
    /// the function runs on, as it does in AWS.
    pub async fn send(self, services: DispatcherHandle) -> Result<Value, StateError> {
        let request = self.request()?;
        let dispatcher = services.dispatcher().ok_or_else(|| {
            StateError::runtime(
                "The services are not connected to the Step Functions service: call `connect` on \
                 the DispatcherHandle given to SfnService::with_execution",
            )
        })?;
        let response = tokio::spawn(async move { dispatcher.dispatch(request).await })
            .await
            .map_err(|e| StateError::new("Lambda.SdkClientException", e.to_string()))?;
        self.result(&response)
    }

    fn result(&self, response: &MockResponse) -> Result<Value, StateError> {
        let header = |name: &str| response.headers.get(name).and_then(|v| v.to_str().ok());
        let body = String::from_utf8_lossy(&response.body);
        let payload: Option<Value> = serde_json::from_str(&body).ok();
        if response.status >= 300 {
            let field = |names: [&str; 2]| {
                let payload = payload.as_ref()?;
                names.iter().find_map(|n| payload.get(n)?.as_str())
            };
            let kind = header("x-amzn-errortype")
                .or_else(|| field(["__type", "Code"]))
                .map(|kind| kind.split(':').next().unwrap_or(kind))
                .unwrap_or("ServiceException");
            let message = field(["Message", "message"]).unwrap_or(&body);
            return Err(StateError::new(
                format!("Lambda.{kind}"),
                format!(
                    "{message} (Service: Lambda, Status Code: {})",
                    response.status
                ),
            ));
        }
        if header(EXECUTION_HEADER) == Some("stub") {
            return Err(StateError::new(
                TASK_FAILED,
                format!(
                    "winterbaume did not run the function '{}': Lambda gave its stub answer \
                     (reason: {})",
                    self.function,
                    header(STUB_REASON_HEADER).unwrap_or("unknown")
                ),
            ));
        }
        if header("x-amz-function-error").is_some() {
            let error = payload
                .as_ref()
                .and_then(|p| p.get("errorType")?.as_str())
                .unwrap_or("Lambda.Unknown");
            return Err(StateError::new(error, body));
        }

        let mut result = json!({
            "StatusCode": response.status,
            "SdkHttpMetadata": {"HttpStatusCode": response.status},
            "SdkResponseMetadata": {
                "RequestId": header("x-amzn-requestid")
                    .map_or_else(|| uuid::Uuid::new_v4().to_string(), String::from),
            },
        });
        let headers: Map<String, Value> = response
            .headers
            .iter()
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.into())))
            .collect();
        result["SdkHttpMetadata"]["HttpHeaders"] = headers.into();
        if let Some(version) = header("x-amz-executed-version") {
            result["ExecutedVersion"] = version.into();
        }
        if let Some(log) = header("x-amz-log-result") {
            result["LogResult"] = log.into();
        }
        // An asynchronous invocation has no payload to give.
        if !body.is_empty() {
            result["Payload"] = payload.unwrap_or_else(|| body.into_owned().into());
        }
        Ok(result)
    }
}
