//! axum 0.8 integration (feature `axum`).
//!
//! ```no_run
//! use axum::{routing::post, Router};
//! use hitechcloud_registrar_web::axum::{webhook_layer, VerifiedWebhook, RegistrarWebhook};
//!
//! async fn handle(VerifiedWebhook(event): RegistrarWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let app: Router = Router::new()
//!     .route("/webhooks/registrar", post(handle))
//!     .layer(webhook_layer());
//! ```

use std::sync::Arc;

use axum::Extension;

pub use hitechcloud_core::axum::{client_layer, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, RegistrarVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type RegistrarWebhook = VerifiedWebhook<RegistrarVerifier>;

/// Extractor for the shared SDK client registered with [`client_layer`].
pub type RegistrarClient = SharedClient<sdk::Client>;

/// Layer registering a verifier that reads `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET`.
pub fn webhook_layer() -> Extension<Arc<RegistrarVerifier>> {
    webhook_layer_with(RegistrarVerifier::from_env())
}

/// Layer registering a given verifier.
pub fn webhook_layer_with(verifier: RegistrarVerifier) -> Extension<Arc<RegistrarVerifier>> {
    hitechcloud_core::axum::webhook_layer(verifier)
}
