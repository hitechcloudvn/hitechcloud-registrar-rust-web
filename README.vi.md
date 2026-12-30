<p align="center"><img src="docs/presentation/images/banner-vi.png" alt="HiTechCloud Registrar cho Rust web: Extractor webhook HiTechCloud Registrar đã kiểm chữ ký cho axum và actix-web"></p>

# HiTechCloud Registrar cho Rust web

[English](README.md) · **Tiếng Việt**

Crate Rust nhận webhook từ HiTechCloud Registrar. Extractor kiểm chữ ký và đọc sự kiện trước khi handler chạy, nên yêu cầu chưa kiểm không bao giờ trở thành tham số của handler. Crate còn chia sẻ một client SDK. Dành cho dịch vụ dùng axum 0.8 hoặc actix-web 4; chọn framework bằng feature của Cargo.

**Showcase**: [tính năng, luồng xử lý, thành phần](docs/presentation/SHOWCASE.vi.md) · **Bài giới thiệu**: [PowerPoint](docs/presentation/hitechcloud-registrar-rust-web-vi.pptx), [PDF](docs/presentation/hitechcloud-registrar-rust-web-vi.pdf)

<p align="center"><img src="docs/presentation/images/features-vi.png" alt="Webhook nhà đăng ký trong Rust: Extractor đã kiểm; Sự kiện có kiểu; axum và actix-web; Client dùng chung; Lỗi dạng JSON; Verifier tự tạo"></p>

## Cách hoạt động

<p align="center"><img src="docs/presentation/images/flow-vi.png" alt="Có sự kiện → Extractor kiểm tra → Handler chạy → Yêu cầu sai bị chặn"></p>

## Các crate

[![CI](https://github.com/hitechcloudvn/hitechcloud-registrar-rust-web/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-registrar-rust-web/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/hitechcloud-registrar-web)](https://crates.io/crates/hitechcloud-registrar-web)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

| Crate | Vai trò |
| --- | --- |
| [`hitechcloud-registrar-web`](https://crates.io/crates/hitechcloud-registrar-web) | Crate này: extractor cho axum 0.8 (feature `axum`) và actix-web 4 (feature `actix`) |
| [`hitechcloud-registrar`](https://crates.io/crates/hitechcloud-registrar) | Client API và `verify_webhook`, lấy từ [SDK HiTechCloud Registrar](https://github.com/hitechcloudvn/hitechcloud-registrar-sdk) |
| [`hitechcloud-core`](https://crates.io/crates/hitechcloud-core) | Cấu hình chung, trait verifier và phản hồi lỗi ([kho mã](https://github.com/hitechcloudvn/hitechcloud-rust-core)) |

## Cài đặt

```toml
[dependencies]
hitechcloud-registrar-web = { version = "0.1", features = ["axum"] }
```

Dùng `features = ["actix"]` cho actix-web.

## Cấu hình

| Biến | Công dụng |
| --- | --- |
| `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET` | Secret ký webhook (bắt buộc để nhận webhook; không đặt: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_REGISTRAR_URL` | Địa chỉ API (mặc định `https://epp.hitechcloud.vn/v1`) |
| `HITECHCLOUD_REGISTRAR_KEY`, `HITECHCLOUD_REGISTRAR_SECRET` | Thông tin xác thực API cho client dùng chung |
| `HITECHCLOUD_REGISTRAR_TIMEOUT`, `HITECHCLOUD_REGISTRAR_MAX_RETRIES` | Thời gian chờ (giây) và số lần thử lại của client |

Registrar API dùng khoá bearer: chỉ cần `_KEY`, để trống `_SECRET`.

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
    .layer(webhook_layer())                                  // secret lấy từ HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_registrar_web::client_from_env()?));
```

Với axum, extractor webhook đọc body nên phải là tham số cuối cùng của handler.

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

## Xác minh webhook

Extractor đọc nguyên văn body, kiểm tra header `X-Registrar-Signature` bằng `verify_webhook` của SDK (`sha256_prefixed_ts_dot_body`, header thời gian `X-Registrar-Timestamp`, dung sai 300 giây) rồi mới chạy handler. Khi lỗi trả JSON `{"ok": false, "error": "...", "message": "..."}`:

| Mã | `error` | Khi nào |
| --- | --- | --- |
| 401 | `invalid_signature` | thiếu header, sai chữ ký, timestamp quá hạn hoặc JSON không hợp lệ |
| 500 | `webhook_secret_not_configured` | chưa đặt `HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET` |

`WebhookEvent` có `event_type`, `id`, `data` và toàn bộ `payload`. Các sự kiện được tài liệu hoá: `domain.register`, `domain.transfer`, `domain.renew`, `domain.restore`, `domain.status_changed`, `domain.delete_requested`, `domain.delete`, `domain.nameservers`, `domain.contacts`, `domain.lock`, `domain.privacy`, `domain.dns`, `domain.dnssec`, `domain.host.upsert`, `domain.host.delete`, `domain.statuses`, `domain.transfer_approve`, `domain.transfer_reject`, `domain.transfer_cancel`, `domain.epp_code`, `domain.epp_code_send`, `domain.restore_report`, `operation.succeeded`.
Dùng `RegistrarVerifier::new(secret)` với `webhook_layer_with` / `webhook_data_with` để tự truyền secret, và `.with_tolerance(seconds)` để đổi khoảng thời gian chấp nhận.

## Ví dụ

```bash
HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_REGISTRAR_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Phát triển

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Sinh tự động bởi hitechcloud-sdk-generator từ manifest HiTechCloud Registrar; không sửa tay.

## Giấy phép

MIT, xem [LICENSE](LICENSE).

## Tài liệu dự án

[Giấy phép](LICENSE) · [Chính sách bảo mật](SECURITY.md) · [Đóng góp](CONTRIBUTING.md) · [Quy tắc ứng xử](CODE_OF_CONDUCT.md) · [Hỗ trợ](SUPPORT.md) · [Nhật ký thay đổi](CHANGELOG.md)
