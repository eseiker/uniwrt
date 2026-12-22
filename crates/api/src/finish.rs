//! [`writes`]: a request that changes state runs to its end, even when its client goes away.
//! hyper drops a handler's future with its connection, at whichever `await` it is: a revision
//! would be committed without its audit entry or word to the engine, or a job's targets held for
//! a job that never starts. So writes run in a task of their own, which the connection only
//! waits for. Reads are dropped as before: nobody wants their answer.

use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse as _, Response},
};
use tracing::Instrument as _;

use crate::{ApiError, security};

pub(crate) async fn writes(request: Request, next: Next) -> Response {
    if security::reads(request.method()) {
        return next.run(request).await;
    }
    let handled = tokio::spawn(next.run(request).in_current_span()).await;
    handled.unwrap_or_else(|err| match err.try_into_panic() {
        // The server's panic layer answers it, as for a read.
        Ok(panic) => std::panic::resume_unwind(panic),
        Err(err) => ApiError::Internal(format!("a request was stopped: {err}")).into_response(),
    })
}

#[cfg(test)]
mod tests {
    use std::{sync::Arc, time::Duration};

    use axum::{
        Router,
        body::Body,
        http::{Method, Request},
        middleware,
        routing::get,
    };
    use tokio::sync::{Notify, mpsc};
    use tower::ServiceExt as _;

    /// Whether a handler of `method` still ends after its client left while it waited.
    async fn ends(method: Method) -> bool {
        let (steps, mut step) = mpsc::unbounded_channel();
        let go = Arc::new(Notify::new());
        let gate = Arc::clone(&go);
        let handler = move || async move {
            let _ = steps.send("started");
            gate.notified().await;
            let _ = steps.send("ended");
        };
        let app = Router::new()
            .route("/", get(handler.clone()).post(handler))
            .layer(middleware::from_fn(super::writes));
        let request = Request::builder()
            .method(method)
            .uri("/")
            .body(Body::empty())
            .unwrap();
        let client = tokio::spawn(app.oneshot(request));
        assert_eq!(step.recv().await, Some("started"));
        client.abort();
        assert!(client.await.unwrap_err().is_cancelled());
        go.notify_one();
        let ended = tokio::time::timeout(Duration::from_secs(5), step.recv()).await;
        ended.expect("the handler ends or is dropped") == Some("ended")
    }

    #[tokio::test]
    async fn a_write_ends_without_its_client_and_a_read_is_dropped() {
        assert!(ends(Method::POST).await);
        assert!(!ends(Method::GET).await);
    }
}
