//! actix-web 4 integration (feature `actix`).
//!
//! ```no_run
//! use actix_web::{web, App};
//! use hitechcloud_registrar_web::actix::{webhook_data, VerifiedWebhook, RegistrarWebhook};
//!
//! async fn handle(VerifiedWebhook(event): RegistrarWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let _app = App::new()
//!     .app_data(webhook_data())
//!     .route("/webhooks/registrar", web::post().to(handle));
//! ```

use actix_web::web;

pub use hitechcloud_core::actix::{client_data, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, RegistrarVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type RegistrarWebhook = VerifiedWebhook<RegistrarVerifier>;

/// Extractor for the shared SDK client registered with [`client_data`].
pub type RegistrarClient = SharedClient<sdk::Client>;

/// App data registering a verifier that reads `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET`.
pub fn webhook_data() -> web::Data<RegistrarVerifier> {
    webhook_data_with(RegistrarVerifier::from_env())
}

/// App data registering a given verifier.
pub fn webhook_data_with(verifier: RegistrarVerifier) -> web::Data<RegistrarVerifier> {
    hitechcloud_core::actix::webhook_data(verifier)
}
