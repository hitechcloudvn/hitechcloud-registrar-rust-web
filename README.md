<p align="center"><img src="docs/presentation/images/banner-en.png" alt="HiTechCloud Registrar for Rust web: Verified HiTechCloud Registrar webhook extractors for axum and actix-web"></p>

# HiTechCloud Registrar for Rust web

**English** · [Tiếng Việt](README.vi.md)

Rust crate that receives webhooks from HiTechCloud Registrar. The extractor checks the signature and parses the event before your handler runs, so an unverified request never becomes a handler argument. It also shares one SDK client. For services built with axum 0.8 or actix-web 4; pick the framework with a Cargo feature.

**Showcase**: [features, flow, components](docs/presentation/SHOWCASE.md) · **Overview deck**: [PowerPoint](docs/presentation/hitechcloud-registrar-rust-web-en.pptx), [PDF](docs/presentation/hitechcloud-registrar-rust-web-en.pdf)

<p align="center"><img src="docs/presentation/images/features-en.png" alt="Registrar webhooks in Rust: Verified extractor; Typed event; axum and actix-web; Shared client; JSON failures; Your own verifier"></p>

## How it works

<p align="center"><img src="docs/presentation/images/flow-en.png" alt="Event happens → The extractor checks it → Handler runs → Bad requests stop"></p>

## Crates

[![CI](https://github.com/hitechcloudvn/hitechcloud-registrar-rust-web/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-registrar-rust-web/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/hitechcloud-registrar-web)](https://crates.io/crates/hitechcloud-registrar-web)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

| Crate | Role |
| --- | --- |
| [`hitechcloud-registrar-web`](https://crates.io/crates/hitechcloud-registrar-web) | This crate: extractors for axum 0.8 (feature `axum`) and actix-web 4 (feature `actix`) |
| [`hitechcloud-registrar`](https://crates.io/crates/hitechcloud-registrar) | API client and `verify_webhook`, from the [HiTechCloud Registrar SDK](https://github.com/hitechcloudvn/hitechcloud-registrar-sdk) |
| [`hitechcloud-core`](https://crates.io/crates/hitechcloud-core) | Shared configuration, verifier trait and error answers ([repository](https://github.com/hitechcloudvn/hitechcloud-rust-core)) |

## Installation

```toml
[dependencies]
hitechcloud-registrar-web = { version = "0.1", features = ["axum"] }
```

Use `features = ["actix"]` for actix-web.

## Configuration

| Variable | Purpose |
| --- | --- |
| `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET` | Webhook signing secret (required to receive webhooks; unset: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_REGISTRAR_URL` | API base URL (default `https://epp.hitechcloud.vn/v1`) |
| `HITECHCLOUD_REGISTRAR_KEY`, `HITECHCLOUD_REGISTRAR_SECRET` | API credentials for the shared client |
| `HITECHCLOUD_REGISTRAR_TIMEOUT`, `HITECHCLOUD_REGISTRAR_MAX_RETRIES` | Client timeout (seconds) and retries |

The Registrar API uses a bearer key: only `_KEY` is needed, leave `_SECRET` empty.

## axum

```rust
use axum::{routing::post, Router};
use hitechcloud_registrar_web::axum::{
    client_layer, webhook_layer, VerifiedWebhook, RegistrarClient, RegistrarWebhook,
};

async fn webhook(client: RegistrarClient, VerifiedWebhook(event): RegistrarWebhook) -> &'static str {
    match event.event_type.as_str() {
        "domain.register" => { /* event.data */ }
        _ => {}
    }
    "ok"
}

let app: Router = Router::new()
    .route("/webhooks/registrar", post(webhook))
    .layer(webhook_layer())                                  // secret from HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_registrar_web::client_from_env()?));
```

In axum the webhook extractor reads the body, so it must be the last handler argument.

## actix-web

```rust
use actix_web::{web, App};
use hitechcloud_registrar_web::actix::{client_data, webhook_data, VerifiedWebhook, RegistrarWebhook};

async fn webhook(VerifiedWebhook(event): RegistrarWebhook) -> &'static str {
    "ok"
}

App::new()
    .app_data(webhook_data())
    .app_data(client_data(hitechcloud_registrar_web::client_from_env()?))
    .route("/webhooks/registrar", web::post().to(webhook));
```

## Webhook verification

The extractor reads the raw body, checks the `X-Registrar-Signature` header with the SDK's `verify_webhook` (`sha256_prefixed_ts_dot_body`, timestamp header `X-Registrar-Timestamp`, tolerance 300 s) and only then runs the handler. Failures answer JSON `{"ok": false, "error": "...", "message": "..."}`:

| Status | `error` | When |
| --- | --- | --- |
| 401 | `invalid_signature` | missing header, bad signature, stale timestamp or invalid JSON |
| 500 | `webhook_secret_not_configured` | `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET` is not set |

`WebhookEvent` exposes `event_type`, `id`, `data` and the full `payload`. Documented events: `domain.register`, `domain.transfer`, `domain.renew`, `domain.restore`, `domain.status_changed`, `domain.delete_requested`, `domain.delete`, `domain.nameservers`, `domain.contacts`, `domain.lock`, `domain.privacy`, `domain.dns`, `domain.dnssec`, `domain.host.upsert`, `domain.host.delete`, `domain.statuses`, `domain.transfer_approve`, `domain.transfer_reject`, `domain.transfer_cancel`, `domain.epp_code`, `domain.epp_code_send`, `domain.restore_report`, `operation.succeeded`.
Use `RegistrarVerifier::new(secret)` with `webhook_layer_with` / `webhook_data_with` to pass the secret yourself, and `.with_tolerance(seconds)` to change the timestamp window.

## Examples

```bash
HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Development

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Generated by hitechcloud-sdk-generator from the HiTechCloud Registrar manifest; do not edit by hand.

## License

MIT, see [LICENSE](LICENSE).

## Project documents

[License](LICENSE) · [Security policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md) · [Changelog](CHANGELOG.md)
