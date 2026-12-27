# HiTechCloud Registrar cho axum và actix-web

[English](README.md)

Gói tích hợp framework web Rust cho [HiTechCloud Registrar](https://developers.hitechcloud.vn/sdk): extractor xác minh webhook cho axum 0.8 và actix-web 4, cùng client [SDK HiTechCloud Registrar](https://github.com/hitechcloudvn/hitechcloud-registrar-sdk) dùng chung, xây trên [`hitechcloud-core`](https://github.com/hitechcloudvn/hitechcloud-rust-core).

## Cài đặt (trong khi crate chưa lên crates.io)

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
