# libsqlite3-libsql-sys

Drop-in replacement for [`libsqlite3-sys`](https://github.com/rusqlite/rusqlite) that uses [libSQL](https://github.com/tursodatabase/libsql) (Turso's SQLite fork) as the bundled engine.

This enables **Diesel**, **rusqlite**, and any other crate depending on `libsqlite3-sys` to use libSQL's extended features without code changes.

## What you get

- **`BEGIN CONCURRENT`** — optimistic multi-writer transactions
- **Row-level MVCC** — up to 4x write throughput, fewer `SQLITE_BUSY` errors
- **`ALTER TABLE ALTER COLUMN`** — DDL extension not available in stock SQLite
- **100% SQLite compatibility** — all existing queries, migrations, and schemas work unchanged

## Usage

Add a `[patch]` section to your workspace `Cargo.toml`:

```toml
[patch.crates-io]
libsqlite3-sys = { git = "https://github.com/jlucaso1/libsqlite3-libsql-sys", branch = "main" }
```

That's it. All crates in your dependency tree that depend on `libsqlite3-sys` will now use libSQL.

### With Diesel

```toml
[dependencies]
diesel = { version = "2", features = ["sqlite", "r2d2"] }

[patch.crates-io]
libsqlite3-sys = { git = "https://github.com/jlucaso1/libsqlite3-libsql-sys", branch = "main" }
```

Use `BEGIN CONCURRENT` via raw SQL:

```rust
use diesel::sql_query;
use diesel::RunQueryDsl;

sql_query("BEGIN CONCURRENT").execute(&mut conn)?;
// ... your queries ...
sql_query("COMMIT").execute(&mut conn)?;
```

## How it works

This crate is a fork of `libsqlite3-sys` with only the bundled C amalgamation (`sqlite3.c`, `sqlite3.h`, `sqlite3ext.h`) swapped from stock SQLite to libSQL's fork. The `build.rs`, crate name (`libsqlite3-sys`), and `links = "sqlite3"` are preserved, making Cargo's `[patch]` mechanism work seamlessly.

## Version tracking

| This crate | libSQL base | Upstream libsqlite3-sys |
|-----------|-------------|------------------------|
| 0.35.0    | SQLite 3.45.1 (libSQL fork) | 0.35.0 |

## License

MIT (same as upstream `libsqlite3-sys`)
