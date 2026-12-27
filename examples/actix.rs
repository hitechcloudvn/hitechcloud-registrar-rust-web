//! actix-web server receiving HiTechCloud Registrar webhooks.
//!
//! `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET=<secret from the portal> cargo run --example actix --features actix`
//! then point the webhook of your HiTechCloud Registrar account at `https://<your host>/webhooks/registrar`.

use actix_web::{web, App, HttpResponse, HttpServer};
use hitechcloud_registrar_web::actix::{
    client_data, webhook_data, RegistrarClient, RegistrarWebhook, VerifiedWebhook,
};

async fn webhook(
    _client: RegistrarClient,
    VerifiedWebhook(event): RegistrarWebhook,
) -> HttpResponse {
    println!("{} {}", event.event_type, event.data);
    HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let client = hitechcloud_registrar_web::client_from_env().map_err(std::io::Error::other)?;
    let client = client_data(client);
    let verifier = webhook_data();
    HttpServer::new(move || {
        App::new()
            .app_data(verifier.clone())
            .app_data(client.clone())
            .route("/webhooks/registrar", web::post().to(webhook))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
