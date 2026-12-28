# chat_ws

Backend **REST API & Real-Time WebSocket Chat Server** yang dibangun menggunakan **Rust**, **Axum**, **SQLx (PostgreSQL)**, **JWT**, dan **Scalar OpenAPI**.

## Fitur Utama

- **Autentikasi JWT & Argon2:** Registrasi (`POST /register`) dan login (`POST /login`) dengan password hashing Argon2id serta token JWT (`Bearer`).
- **Manajemen Room:** Membuat room (`POST /rooms`) dan melihat daftar room (`GET /rooms`).
- **Real-Time WebSocket Per-Room:** Koneksi `ws://<host>:3000/ws/{room_id}?token=<JWT_TOKEN>` dengan broadcast terisolasi per room menggunakan `WSHub` (`tokio::sync::broadcast` + `Arc<str>`), heartbeat `Ping` tiap 30 detik, dan cleanup room kosong otomatis.
- **Riwayat Pesan & Cursor Pagination:** Mengambil riwayat pesan per room (`GET /rooms/{room_id}/messages?limit=50&before=...`) yang tersimpan di PostgreSQL.
- **Dokumentasi Interaktif Scalar:** OpenAPI UI tersedia langsung di `GET /docs`.
- **Docker Ready:** Dilengkapi `dockerfile` multi-stage build dan `docker-compose.yml` dengan PostgreSQL `healthcheck`.

## Struktur Proyek

```text
chat_ws/
├── migrations/
│   ├── 0001_create_message.sql
│   ├── 0002_create_users.sql
│   └── 0003_create_rooms.sql
├── src/
│   ├── auth.rs          # Argon2 hashing, JWT, dan Axum AuthUser extractor
│   ├── config.rs        # Loader konfigurasi dari environment variable
│   ├── docs.rs          # Spesifikasi OpenAPI (utoipa)
│   ├── error.rs         # AppError -> HTTP response mapping
│   ├── handlers.rs      # HTTP handlers (register, login, rooms, messages)
│   ├── main.rs          # Entrypoint server, PgPool, dan sqlx::migrate!
│   ├── models.rs        # Struct DTO & database row (FromRow / ToSchema)
│   ├── repository.rs    # Query SQLx PostgreSQL
│   ├── routes.rs        # Axum router, CORS, TraceLayer, dan Scalar /docs
│   ├── state.rs         # AppState (db, hub, config)
│   └── ws/
│       ├── handler.rs   # WebSocket upgrade & tokio::select! loop
│       └── hub.rs       # WSHub broadcast per-room & cleanup
├── .env.example
├── docker-compose.yml
└── dockerfile
```

## Persiapan Environment

1. Salin `.env.example` menjadi `.env`:
   ```bash
   cp .env.example .env
   ```
2. Generate `JWT_SECRET` yang aman (32 byte hex):
   ```bash
   openssl rand -hex 32
   ```
3. Tempelkan hasilnya ke `JWT_SECRET=` di dalam file `.env`.

## Cara Menjalankan

### Opsi 1: Docker Compose (Full Stack)
```bash
docker compose up -d --build
docker compose logs -f chat-ws
```

### Opsi 2: Lokal dengan Cargo (PostgreSQL di Docker)
1. Nyalakan hanya container PostgreSQL:
   ```bash
   docker compose up -d postgres
   ```
2. Jalankan server Rust:
   ```bash
   cargo run
   ```

Server akan berjalan di `http://127.0.0.1:3000` dan dokumentasi Scalar dapat dibuka di **`http://127.0.0.1:3000/docs`**.

## Dokumentasi Endpoint

### REST API
Dokumentasi interaktif lengkap tersedia di `http://127.0.0.1:3000/docs`:
- `GET /health` — Health check server
- `GET /app-info` — Info aplikasi & environment
- `POST /register` — Registrasi user baru
- `POST /login` — Login & dapatkan JWT token
- `POST /rooms` — Buat room baru *(Bearer Auth)*
- `GET /rooms` — Daftar semua room *(Bearer Auth)*
- `GET /rooms/{room_id}/messages` — Riwayat pesan room dengan pagination *(Bearer Auth)*

### WebSocket
- **URL:** `ws://127.0.0.1:3000/ws/<ROOM_ID>?token=<JWT_TOKEN>`
- **Kirim pesan (`ClientMessage`):**
  ```json
  {
    "room_id": "<ROOM_ID>",
    "content": "Halo dari client!"
  }
  ```
- **Terima broadcast (`ServerMessage`):**
  ```json
  {
    "id": "uuid",
    "room_id": "uuid",
    "sender_id": "uuid",
    "content": "Halo dari client!",
    "created_at": "2026-12-28T00:00:00Z"
  }
  ```

## Pengujian (`cargo test`)

Jalankan seluruh unit test (Auth JWT/Argon2 & isolasi room `WSHub`):
```bash
cargo test
```
