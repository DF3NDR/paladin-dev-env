# paladin-storage

SQL-backed repository adapters for the Paladin framework.

## Purpose

`paladin-storage` provides repository implementations for SQL persistence in SQLite and MySQL environments.

## Key Modules

- `sqlite_content_repository`: SQLite-backed content repository.
- `sqlite_user_repository`: SQLite-backed user repository.
- `mysql_content_repository`: MySQL-backed content repository.

## Usage

```rust
use paladin_storage::sqlite_content_repository;
use paladin_storage::sqlite_user_repository;

// Instantiate repository adapters in the infrastructure layer.
let _content_repo = std::any::type_name::<sqlite_content_repository::SqliteContentRepository>();
let _user_repo = std::any::type_name::<sqlite_user_repository::SqliteUserRepository>();
```

## Feature Flags

- `default = ["sqlite"]`
- `sqlite`: Enable SQLite repository adapters.
- `mysql`: Enable MySQL repository adapters.

## MySQL connections and TLS

With sqlx 0.9 the `mysql` feature builds without the RSA authentication backend (`mysql-rsa` is not enabled). An account that authenticates with `caching_sha2_password` or `sha256_password` must therefore connect over TLS. Use `ssl-mode=verify_identity` (or `verify_ca` with `ssl-ca=<path>` where the server certificate's host name cannot be verified), because only those two modes check the server certificate. `required` and the default `preferred` also authenticate when the server offers TLS, but they encrypt the connection and accept any server certificate and host name, so they do not protect the password from an active man-in-the-middle. Over a non-TLS connection (`ssl-mode=disabled`, or a server without TLS) the connection fails with:

```text
error with configuration: RSA auth backend disabled; enable feature `mysql-rsa` (or `rsa` if using sqlx-mysql directly) or use TLS.
```

`mysql_native_password` accounts are unaffected. This was measured on MySQL 8.0.46 (2026-12-07) and repeated on the `mysql:8.0` container image, 8.0.45 (2026-12-08). A non-TLS login can still succeed while the server holds a cached credential from an earlier successful login, so test with a cold cache before concluding a deployment is safe. See `MIGRATION.md` section 12.1, row M-B-60.

## SQLite engine

SQLite is bundled through sqlx's `sqlite-bundled` and `sqlite-unlock-notify` features. Every backend feature that builds `sqlx-sqlite` (`sqlite`, `mysql`, `postgres`) also declares `libsqlite3-sys >= 0.39.0`, which closes RUSTSEC-2026-0459; `deny.toml` bans anything older.
