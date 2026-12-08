# sqlx 0.8.6 Garrison and Vault fixture

`memory_sqlite_0.8.6.db` is a genuine SQLite database written by `SqliteGarrison::connect` and
`SqliteVault::new` on a tree whose `Cargo.lock` locks sqlx 0.8.6 (SEC-12, Phase 63 D-07, D-08).
The upgrade tests in `crates/paladin-memory/tests/sqlx_08_upgrade.rs` open a temporary copy of it
through those same two constructors, read the seeded data back, and assert that every column of
every `_sqlx_migrations` row is identical before and after the open.

The file must never be regenerated after the lock moves to sqlx 0.9: a file written by 0.9 proves
nothing about 0.8 databases. The generator refuses to run unless the lock still reads sqlx 0.8.6
and the fixture does not exist. To reproduce the bytes, check out the generating commit below and
run the generator command.

## Provenance

| Field | Value |
|-------|-------|
| Generating commit | `6733c06c8e82bbb5c06b4b6653d8c67b401c3e60` (parent of the commit that adds this file) |
| sqlx | 0.8.6 (as locked at the generating commit) |
| libsqlite3-sys | 0.30.1 (as locked at the generating commit) |
| rustc | `rustc 1.97.1 (8bab26f4f 2026-07-14)` |
| Generator command | `PALADIN_WRITE_SQLX_086_FIXTURES=1 cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade -- --ignored generate_sqlx_086_fixture --nocapture` |
| Journal mode | WAL, checkpointed with `PRAGMA wal_checkpoint(TRUNCATE)`, no `-wal` or `-shm` sidecar |
| Size | 94208 bytes |
| sha256 | `26d177cb7cbaf48757a2861c380093255535b80dd79edfb780676ea7315bd732` |

## Seeds

| Store | Seed |
|-------|------|
| Garrison paladin id | `fixture-paladin` |
| Garrison entry one (role `user`) | `Garrison fixture entry one written by sqlx 0.8.6` |
| Garrison entry two (role `user`) | `Garrison fixture entry two written by sqlx 0.8.6` |
| Vault namespace | `fixture-garrison-notes` |
| Vault key | `fixture-key` |
| Vault value | `{"note": "vault fixture record written by sqlx 0.8.6"}` |

## Independent reader (python3 `sqlite3`, on a scratch copy)

| Query | Result |
|-------|--------|
| `SELECT count(*) FROM _sqlx_migrations` | 3 |
| `PRAGMA journal_mode` | `wal` |
| Garrison rows for `fixture-paladin` | 2 |
| Vault rows for `fixture-garrison-notes` | 1 |

The seed text is benign by construction. The file is binary, so the repository key-shape scan
skips it; a byte-level regex scan for credential shapes was run against it instead (T-63-01).
