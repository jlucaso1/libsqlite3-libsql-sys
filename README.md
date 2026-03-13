# libsqlite3-libsql-sys

Drop-in replacement for [`libsqlite3-sys`](https://github.com/rusqlite/rusqlite) that uses [Turso](https://github.com/tursodatabase/turso) (a pure-Rust SQLite implementation) as the backend engine.

> **Note:** Despite the repo name containing "libsql", this crate uses **Turso** (pure-Rust SQLite, formerly known as Limbo), **not** [libSQL](https://github.com/tursodatabase/libsql) (the C fork of SQLite). The repo name is kept for historical reasons.

This enables **Diesel**, **rusqlite**, and any other crate depending on `libsqlite3-sys` to use Turso without code changes.

## What you get

- **Pure Rust** — no C compiler needed, no `cc` crate, no system `libsqlite3-dev`
- **SQLite compatibility** — existing queries, migrations, and schemas work unchanged
- **Cross-compilation friendly** — compiles anywhere Rust compiles

## Usage

Add a `[patch]` section to your workspace `Cargo.toml`:

```toml
[patch.crates-io]
libsqlite3-sys = { git = "https://github.com/jlucaso1/libsqlite3-libsql-sys" }
```

That's it. All crates in your dependency tree that depend on `libsqlite3-sys` will now use Turso.

### With Diesel

```toml
[dependencies]
diesel = { version = "2", features = ["sqlite"] }

[patch.crates-io]
libsqlite3-sys = { git = "https://github.com/jlucaso1/libsqlite3-libsql-sys" }
```

## How it works

This crate provides the same crate name (`libsqlite3-sys`) and `links = "sqlite3"` as the upstream crate, but instead of compiling C code, it links against `turso_sqlite3` which provides `#[no_mangle]` C API-compatible functions implemented in pure Rust. Pre-generated bindings are included so no `bindgen` or C toolchain is needed.

## Status

This is experimental. Turso's C API surface is still growing. Some `libsqlite3-sys` functions may not be implemented yet. Check the [Turso compatibility tracker](https://github.com/tursodatabase/turso) for current coverage.

## License

MIT (same as upstream `libsqlite3-sys`)
