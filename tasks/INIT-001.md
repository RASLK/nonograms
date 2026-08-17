# [INIT]-[001] Workspace Cargo

**Статус:** сделано в инициализации 2026-08-17  
**Дата:** 2026-08-17

## Результат

Virtual workspace Rust (edition 2024, resolver `3`, toolchain stable): члены `crates/nonograms-core` и `crates/nonograms-cli`. Общие `version`, `license`, `rust-version`; `unsafe_code = forbid`, clippy `unwrap_used = deny`. Release: `lto = "thin"`, `codegen-units = 1`, `strip = true` (без `panic = abort`).

## DoD

- [x] `Cargo.toml` — virtual workspace, `members` = core + cli
- [x] `rustfmt.toml` и `.gitignore` на месте
- [x] Линты workspace: forbid unsafe, deny unwrap
- [x] Нет вложенного `.git`, NDK, Slint-окон, секретов

## Изменённые файлы

- `Cargo.toml`
- `rustfmt.toml`
- `.gitignore`
- `crates/nonograms-core/Cargo.toml`
- `crates/nonograms-cli/Cargo.toml`

## ADR

`ADR/003-workspace-and-crates.md` — два crate, core без UI.
