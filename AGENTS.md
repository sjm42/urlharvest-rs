# Repository Guidelines

## Project Structure & Module Organization

This repository contains one Rust crate, `urlharvest`, for harvesting IRC log URLs, storing them in PostgreSQL, and generating/searching HTML output.

- `src/lib.rs` and `src/*.rs` hold shared code: configuration and startup (`config`), database access (`db_util`), page fetching (`web_util`), HTML metadata extraction (`html_meta`), and small string and map helpers (`str_util`, `hash_util`).
- `src/bin/` contains the runnable tools: `irssi_urlharvest`, `urllog_meta`, `urllog_generator`, `urllog_actions`, and `migrate_db`.
- `migrations/` contains SQLx database migrations applied at startup.
- `templates/` contains Tera (`.tera`) and Handlebars (`.hbs`) HTML templates.
- `static/` contains the stylesheet and scripts shared by the generated pages and the search UI.
- `tests/` contains database integration tests, and fixtures in `tests/support/` that the binaries' own tests share.
- `config/urlharvest.json` is the example runtime configuration.

## Build, Test, and Development Commands

- `cargo build` builds all binaries in debug mode.
- `cargo build --release` builds optimized deployment binaries.
- `cargo test` runs the Rust test suite, except the database tests (see Testing Guidelines).
- `cargo fmt --check` verifies formatting without changing files.
- `cargo clippy --all-targets --all-features` runs Rust lints across library and binaries.
- `cargo outdated --root-deps-only` checks for direct dependency updates.
- `cargo run --bin urllog_actions -- -c config/urlharvest.json` runs the search server with the sample config, which expects PostgreSQL and the templates deployed as described in `README.md`.
- `./install.sh` installs the four service binaries under `$HOME/urlharvest/bin/`.

PostgreSQL is required for runtime behavior. The schema is managed by SQLx migrations in `migrations/`.

## Coding Style & Naming Conventions

Use Rust 2024 on the stable toolchain defined in `rust-toolchain.toml`. Follow `rustfmt.toml`: 120-column width, crate-granular imports, and grouped standard/external/crate imports. Use idiomatic Rust names: `snake_case` for functions, variables, and modules; `CamelCase` for types; `SCREAMING_SNAKE_CASE` for constants.

Keep shared logic in `src/*.rs`; put binary-specific orchestration in `src/bin/<name>.rs`. Prefer `anyhow::Result` for application-level errors and typed errors where callers need to branch on failure.

Common imports are re-exported from `src/lib.rs`: library modules use `use crate::*;` and binaries `use urlharvest::*;`. Keep specialized imports local to the module that needs them, and group test-only ones under `#[cfg(test)]` in `src/lib.rs`.

## Testing Guidelines

Add focused unit tests near the code under `#[cfg(test)] mod tests` and use descriptive names such as `parses_irssi_history_markers_with_named_months_and_padded_days`. Always run `cargo test` before submitting behavioral changes.

Tests that need PostgreSQL are in `tests/database.rs` and in the binaries' test modules. Mark them `#[ignore]` and keep their data in temporary tables or a schema of their own. Run them against a disposable database with `URLHARVEST_TEST_DATABASE_URL=postgres:///urlharvest_test cargo test -- --ignored`, always after changing SQL or migrations.

## Changelog

Keep `CHANGELOG.md` up to date. Changes that users notice go under Unreleased, in the same commit as the change: features, fixes, settings, templates, the database, deployment and supported platforms. Describe the effect on the user rather than the code, and add an **Upgrading** note if they must do something. Leave out internal refactoring and routine `cargo update` commits.

A release sets the version in `Cargo.toml` and `Cargo.lock` and moves the entries under a new heading with that number and date, leaving Unreleased empty above it.

Update `README.md` in the same commit too when a change makes it outdated.

## Commit & Pull Request Guidelines

Recent history uses short, direct commit subjects such as `cargo update`. Keep subjects concise and imperative, e.g. `add url parser tests` or `fix search result escaping`.

Pull requests should include a clear description, commands run (`cargo test`, `cargo clippy`, etc.), configuration or migration notes, and linked issues when applicable. Include screenshots only for visible template or search UI changes.

## Security & Configuration Tips

Do not commit real IRC logs, production database URLs, or generated HTML output. Keep `config/urlharvest.json` as an example and pass local secrets through a private config file with `-c <path>`.
