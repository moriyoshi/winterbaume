//! Requests to function URLs ( `https://<url-id>.lambda-url.<region>.on.aws/` ).
//!
//! A request becomes an event of API Gateway's payload format 2.0, and the
//! function's result an HTTP response, as described in
//! <https://docs.aws.amazon.com/lambda/latest/dg/urls-invocation.html>.
//! Whether requests get here is decided by the routers, with
//! [`winterbaume_core::auth::extract_function_url`].

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use http::header::{self, HeaderMap, HeaderName, HeaderValue};
use serde_json::{Value, json};
use tokio::sync::RwLock;
use winterbaume_core::auth::{self, FunctionUrlHost};
use winterbaume_core::{MockRequest, MockResponse, default_account_id, percent_decode};

use crate::execution::{EXECUTION_EXECUTED, InvokeRequest, StubReason, runnable_target};
use crate::handlers::{LambdaService, mark_invoke_response, mark_invoke_stub};
use crate::state::{LambdaState, split_function_ref};
use crate::types::{CorsConfig, FunctionUrlConfig, Permission};

const AUTH_TYPE_IAM: &str = "AWS_IAM";
const RESPONSE_STREAM: &str = "RESPONSE_STREAM";
const REQUEST_ID: HeaderName = HeaderName::from_static("x-amzn-requestid");

impl LambdaService {
    /// Answer a request to a function URL.
    pub(crate) async fn serve_function_url(
        &self,
        host: FunctionUrlHost,
        request: MockRequest,
    ) -> MockResponse {
        let state = self.state.get(default_account_id(), &host.region);
        let config = state
            .read()
            .await
            .function_url_config_by_id(&host.id)
            .cloned();
        let Some(config) = config else {
            return message(404, "Not Found");
        };
        let cors = config
            .cors
            .as_ref()
            .zip(request.headers.get(header::ORIGIN));
        if let Some((cors, origin)) = cors
            && request.method == "OPTIONS"
            && request
                .headers
                .contains_key(header::ACCESS_CONTROL_REQUEST_METHOD)
        {
            return preflight_response(cors, origin);
        }
        let mut response = self
            .run_function_url(&state, &host, &config, &request)
            .await
            .unwrap_or_else(|refusal| refusal);
        if let Some((cors, origin)) = cors {
            add_cors_headers(&mut response.headers, cors, origin);
        }
        response
    }

    /// Run the function for a request to its URL.  `Err` is the answer when
    /// it was not run.
    async fn run_function_url(
        &self,
        state: &RwLock<LambdaState>,
        host: &FunctionUrlHost,
        config: &FunctionUrlConfig,
        request: &MockRequest,
    ) -> Result<MockResponse, MockResponse> {
        let (name, qualifier) = split_function_ref(&config.function_arn);

        // Clone what the run needs and let go of the lock.
        let (executor, version, target) = {
            let state = state.read().await;
            authorise(&state, config, &name, request).map_err(|missing| {
                tracing::warn!(
                    function = name,
                    "a function URL request was refused: {missing}"
                );
                message(403, "Forbidden")
            })?;
            let version = state
                .resolve_qualifier(&name, qualifier.as_deref())
                .map_err(|_| message(404, "Not Found"))?;
            if state
                .functions
                .get(&name)
                .is_some_and(|f| f.reserved_concurrent_executions == Some(0))
            {
                return Err(message(429, "Rate Exceeded."));
            }
            let executor = self
                .executor
                .as_ref()
                .ok_or_else(|| not_run(StubReason::ExecutionDisabled))?;
            if config.invoke_mode.as_deref() == Some(RESPONSE_STREAM) {
                return Err(not_run(StubReason::ResponseStreamUnsupported));
            }
            let blobs = self.blobs.get(default_account_id(), &host.region);
            let target = runnable_target(&state, blobs, executor.as_ref(), &name, &version)
                .map_err(not_run)?;
            (executor, version, target)
        };
        executor.prepare(&target).await.map_err(not_run)?;

        let arn = target.qualified_arn(qualifier.as_deref());
        let mut invocation = InvokeRequest::new(arn, Bytes::new());
        let request_id = invocation.request_id.clone();
        invocation.payload = event(host, config, request, &request_id).to_string().into();
        let outcome = executor.invoke(target, invocation).await.map_err(not_run)?;

        let response = if outcome.function_error.is_some() {
            Err("the function returned an error")
        } else {
            response_from(&outcome.payload)
        };
        let mut response = response.unwrap_or_else(|problem| {
            tracing::warn!(
                function = name,
                payload = %String::from_utf8_lossy(&outcome.payload),
                "a function URL request failed: {problem}"
            );
            MockResponse::rest_json(502, "Internal Server Error")
        });
        mark_invoke_response(&mut response, &version, EXECUTION_EXECUTED);
        if let Ok(id) = request_id.parse() {
            response.headers.insert(REQUEST_ID, id);
        }
        Ok(response)
    }
}

fn message(status: u16, text: &str) -> MockResponse {
    MockResponse::rest_json(status, json!({ "Message": text }).to_string())
}

/// The answer when no code was run.  Not a success, as the stub of `Invoke`
/// is: a caller of a URL would take that for the function's own response.
fn not_run(reason: StubReason) -> MockResponse {
    let mut response = message(
        501,
        &format!("winterbaume did not run the function: {reason}"),
    );
    mark_invoke_stub(&mut response, reason);
    response
}

// ---------------------------------------------------------------------------
// Access
// ---------------------------------------------------------------------------

/// Whether the request may invoke the function through its URL; `Err` says
/// what is missing.
///
/// `AWS_IAM` takes a signed request; neither the signature nor the caller's
/// policies are checked.  `NONE` takes a resource policy that lets everybody
/// call both `lambda:InvokeFunctionUrl` and `lambda:InvokeFunction`.
fn authorise(
    state: &LambdaState,
    config: &FunctionUrlConfig,
    function_name: &str,
    request: &MockRequest,
) -> Result<(), String> {
    if config.auth_type == AUTH_TYPE_IAM {
        return if auth::is_signed(&request.uri, &request.headers) {
            Ok(())
        } else {
            Err("its auth type is AWS_IAM and the request is not signed".to_string())
        };
    }
    let permissions = state
        .function_permissions
        .get(function_name)
        .map_or(&[][..], Vec::as_slice);
    for action in ["lambda:InvokeFunctionUrl", "lambda:InvokeFunction"] {
        if !permissions
            .iter()
            .any(|p| allows_everybody(p, action, &config.auth_type))
        {
            return Err(format!(
                "its auth type is {} and the function's resource policy does not allow {action} \
                 to everybody ( principal * )",
                config.auth_type
            ));
        }
    }
    Ok(())
}

fn allows_everybody(permission: &Permission, action: &str, auth_type: &str) -> bool {
    permission.principal == "*"
        && [action, "lambda:*", "*"].contains(&permission.action.as_str())
        && permission
            .function_url_auth_type
            .as_deref()
            .is_none_or(|t| t == auth_type)
        // Conditions that a request to a URL has no value for.
        && permission.source_arn.is_none()
        && permission.source_account.is_none()
        && permission.principal_org_id.is_none()
        && permission.event_source_token.is_none()
}

// ---------------------------------------------------------------------------
// CORS
// ---------------------------------------------------------------------------

/// The value of `Access-Control-Allow-Origin`, if the origin is allowed.
fn allowed_origin(cors: &CorsConfig, origin: &HeaderValue) -> Option<HeaderValue> {
    let origins = cors.allow_origins.as_deref().unwrap_or_default();
    let any = origins.iter().any(|o| o == "*");
    if any && cors.allow_credentials != Some(true) {
        return Some(HeaderValue::from_static("*"));
    }
    // Browsers refuse `*` for requests with credentials.
    (any || origins.iter().any(|o| o.as_bytes() == origin.as_bytes())).then(|| origin.clone())
}

fn insert_list(headers: &mut HeaderMap, name: HeaderName, values: Option<&Vec<String>>) {
    if let Some(value) = values
        .filter(|v| !v.is_empty())
        .and_then(|v| v.join(",").parse().ok())
    {
        headers.append(name, value);
    }
}

fn add_cors_headers(headers: &mut HeaderMap, cors: &CorsConfig, origin: &HeaderValue) {
    let Some(allowed) = allowed_origin(cors, origin) else {
        return;
    };
    if allowed != "*" {
        headers.append(header::VARY, HeaderValue::from_static("Origin"));
    }
    headers.append(header::ACCESS_CONTROL_ALLOW_ORIGIN, allowed);
    if cors.allow_credentials == Some(true) {
        headers.append(
            header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
            HeaderValue::from_static("true"),
        );
    }
    insert_list(
        headers,
        header::ACCESS_CONTROL_EXPOSE_HEADERS,
        cors.expose_headers.as_ref(),
    );
}

/// The answer to a preflight request, for which the function is not run.
fn preflight_response(cors: &CorsConfig, origin: &HeaderValue) -> MockResponse {
    let mut headers = HeaderMap::new();
    add_cors_headers(&mut headers, cors, origin);
    if headers.contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN) {
        insert_list(
            &mut headers,
            header::ACCESS_CONTROL_ALLOW_METHODS,
            cors.allow_methods.as_ref(),
        );
        insert_list(
            &mut headers,
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            cors.allow_headers.as_ref(),
        );
        if let Some(max_age) = cors.max_age {
            headers.append(header::ACCESS_CONTROL_MAX_AGE, max_age.into());
        }
    }
    MockResponse {
        status: 200,
        headers,
        body: Bytes::new(),
    }
}

// ---------------------------------------------------------------------------
// Request and response payloads
// ---------------------------------------------------------------------------

/// Whether a body of this type is given to the function as text.
fn is_text(headers: &HeaderMap) -> bool {
    if headers.contains_key(header::CONTENT_ENCODING) {
        return false;
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let essence = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    essence.starts_with("text/")
        || essence.ends_with("+json")
        || essence.ends_with("+xml")
        || [
            "application/json",
            "application/javascript",
            "application/xml",
        ]
        .contains(&essence.as_str())
}

/// The request as an event of payload format 2.0.
fn event(
    host: &FunctionUrlHost,
    config: &FunctionUrlConfig,
    request: &MockRequest,
    request_id: &str,
) -> Value {
    let after_scheme = request
        .uri
        .split_once("://")
        .map_or(request.uri.as_str(), |(_, rest)| rest);
    let (authority, path_and_query) = match after_scheme.find(['/', '?']) {
        Some(at) => after_scheme.split_at(at),
        None => (after_scheme, "/"),
    };
    let (path, query) = path_and_query
        .split_once('?')
        .unwrap_or((path_and_query, ""));
    let path = if path.is_empty() { "/" } else { path };

    let mut headers = BTreeMap::<String, String>::new();
    headers.insert("host".to_string(), authority.to_string());
    for name in request.headers.keys() {
        let values: Vec<_> = request
            .headers
            .get_all(name)
            .iter()
            .map(|v| String::from_utf8_lossy(v.as_bytes()))
            .collect();
        headers.insert(name.to_string(), values.join(","));
    }
    let header = |name: &str| headers.get(name).map(String::as_str);
    let cookies: Vec<String> = request
        .headers
        .get_all(header::COOKIE)
        .iter()
        .flat_map(|v| {
            String::from_utf8_lossy(v.as_bytes())
                .split(';')
                .map(|c| c.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|c| !c.is_empty())
        .collect();
    let mut parameters = BTreeMap::<String, String>::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = percent_decode(value);
        parameters
            .entry(percent_decode(name))
            .and_modify(|earlier| {
                earlier.push(',');
                earlier.push_str(&value);
            })
            .or_insert(value);
    }

    let account_id = default_account_id();
    let authorizer = if config.auth_type == AUTH_TYPE_IAM {
        // Only the access key is known; the rest stands for the account.
        let access_key = auth::credential_scope(&request.uri, &request.headers)
            .map(|scope| scope.access_key)
            .unwrap_or_default();
        json!({"iam": {
            "accessKey": access_key,
            "accountId": account_id,
            "callerId": account_id,
            "cognitoIdentity": null,
            "principalOrgId": null,
            "userArn": format!("arn:aws:iam::{account_id}:root"),
            "userId": account_id,
        }})
    } else {
        Value::Null
    };
    let now = chrono::Utc::now();
    let mut event = json!({
        "version": "2.0",
        "routeKey": "$default",
        "rawPath": path,
        "rawQueryString": query,
        "headers": headers,
        "requestContext": {
            "accountId": account_id,
            "apiId": host.id,
            "authentication": null,
            "authorizer": authorizer,
            "domainName": format!("{}.lambda-url.{}.on.aws", host.id, host.region),
            "domainPrefix": host.id,
            "http": {
                "method": request.method,
                "path": path,
                "protocol": "HTTP/1.1",
                "sourceIp": header("x-forwarded-for")
                    .and_then(|v| v.rsplit(',').next())
                    .map_or("127.0.0.1", str::trim),
                "userAgent": header("user-agent").unwrap_or_default(),
            },
            "requestId": request_id,
            "routeKey": "$default",
            "stage": "$default",
            "time": now.format("%d/%b/%Y:%H:%M:%S +0000").to_string(),
            "timeEpoch": now.timestamp_millis(),
        },
        "isBase64Encoded": false,
    });
    if !cookies.is_empty() {
        event["cookies"] = cookies.into();
    }
    if !parameters.is_empty() {
        event["queryStringParameters"] = json!(parameters);
    }
    if !request.body.is_empty() {
        match std::str::from_utf8(&request.body) {
            Ok(text) if is_text(&request.headers) => event["body"] = text.into(),
            _ => {
                event["body"] = STANDARD.encode(&request.body).into();
                event["isBase64Encoded"] = true.into();
            }
        }
    }
    event
}

/// Text of a header or body that a function may have given as another type.
fn scalar(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// The function's result as an HTTP response.
fn response_from(payload: &Bytes) -> Result<MockResponse, &'static str> {
    let result: Value = if payload.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(payload).map_err(|_| "its response is not valid JSON")?
    };
    let Some(status) = result.get("statusCode") else {
        return Ok(MockResponse::rest_json(200, payload.clone()));
    };
    let status = status
        .as_u64()
        .or_else(|| status.as_str()?.parse().ok())
        .filter(|s| (100..600).contains(s))
        .ok_or("its statusCode is not between 100 and 599")? as u16;

    let mut headers = HeaderMap::new();
    for (name, value) in result
        .get("headers")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        let name: HeaderName = name.parse().map_err(|_| "it has an invalid header name")?;
        // The server frames the response itself.
        if [
            header::CONTENT_LENGTH,
            header::TRANSFER_ENCODING,
            header::CONNECTION,
        ]
        .contains(&name)
        {
            continue;
        }
        let value = HeaderValue::from_bytes(scalar(value).as_bytes())
            .map_err(|_| "it has an invalid header value")?;
        headers.append(name, value);
    }
    headers
        .entry(header::CONTENT_TYPE)
        .or_insert(HeaderValue::from_static("application/json"));
    for cookie in result
        .get("cookies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let cookie = HeaderValue::from_bytes(scalar(cookie).as_bytes())
            .map_err(|_| "it has an invalid cookie")?;
        headers.append(header::SET_COOKIE, cookie);
    }
    let body = result.get("body").map(scalar).unwrap_or_default();
    let body = if result.get("isBase64Encoded") == Some(&Value::Bool(true)) {
        STANDARD
            .decode(body)
            .map_err(|_| "its body is not valid base64")?
            .into()
    } else {
        body.into()
    };
    Ok(MockResponse {
        status,
        headers,
        body,
    })
}
