# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-27

### Added
- `RegistrarVerifier` implementing `hitechcloud_core::WebhookVerifier` with the HiTechCloud Registrar SDK (`sha256_prefixed_ts_dot_body` signatures), secret from `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET`.
- `WebhookEvent` with event type, id, data and the full payload.
- Configuration helpers (`config_loader`, `load_config`, `client_options`, `client_from_env`).
- Feature `axum`: `RegistrarWebhook` extractor, `webhook_layer`, `RegistrarClient`.
- Feature `actix`: `RegistrarWebhook` extractor, `webhook_data`, `RegistrarClient`.
