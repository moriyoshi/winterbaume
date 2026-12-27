//! Handing a request to whichever registered service it is for.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};

use crate::service::{MockRequest, MockResponse};

/// Routes a request to the service it is for and returns that service's
/// answer, as an AWS endpoint would.
///
/// [`MockAws::dispatcher`](crate::MockAws::dispatcher) provides one over the
/// services of a mock environment; `winterbaume-server` provides one over
/// its own services.  Code that serves requests arriving from elsewhere (
/// such as the AWS endpoint of a Lambda execution environment ) takes one.
pub trait RequestDispatcher: Send + Sync + 'static {
    fn dispatch(
        &self,
        request: MockRequest,
    ) -> Pin<Box<dyn Future<Output = MockResponse> + Send + '_>>;
}

/// A [`RequestDispatcher`] that is given once it exists.
///
/// A service that calls other services is created before the mock environment
/// or server it belongs to, so it takes this handle, and the dispatcher is
/// connected later.  Clones share the connection.
#[derive(Clone, Default)]
pub struct DispatcherHandle {
    dispatcher: Arc<OnceLock<Arc<dyn RequestDispatcher>>>,
}

impl std::fmt::Debug for DispatcherHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DispatcherHandle")
            .field("connected", &self.is_connected())
            .finish()
    }
}

impl DispatcherHandle {
    pub fn new() -> Self {
        Self::default()
    }

    /// Connect the services.  Only the first call has an effect; whether it
    /// was this one.
    pub fn connect(&self, dispatcher: Arc<dyn RequestDispatcher>) -> bool {
        self.dispatcher.set(dispatcher).is_ok()
    }

    pub fn is_connected(&self) -> bool {
        self.dispatcher.get().is_some()
    }

    /// The dispatcher, once connected.
    pub fn dispatcher(&self) -> Option<Arc<dyn RequestDispatcher>> {
        self.dispatcher.get().cloned()
    }
}

/// The answer for a request that no registered service is for.
pub fn unknown_service_response(uri: &str) -> MockResponse {
    MockResponse::json(
        404,
        serde_json::json!({
            "__type": "UnknownService",
            "message": format!("No service registered for: {uri}"),
        })
        .to_string(),
    )
}
