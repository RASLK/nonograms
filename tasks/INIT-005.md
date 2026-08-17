# [INIT]-[005] CLI nonograms-cli

**Статус:** сделано в инициализации 2026-08-17  
**Дата:** 2026-08-17

## Результат

Тонкий бинарь на `anyhow`: логика в `nonograms-core`. Команды `show`, `check`, `demo` по пути к `.nonogram`.

## DoD

- [x] `show <path>` — размер, подсказки, решение
- [x] `check <path>` — пустая доска → `InProgress`; доска = решение → `Solved`
- [x] `demo <path>` — закрасить решение, напечатать `solved`
- [x] `main.rs` без доменной логики

## Изменённые файлы

- `crates/nonograms-cli/Cargo.toml`
- `crates/nonograms-cli/src/main.rs`

## ADR

Не требовался — CLI как проверка домена на десктопе, UI позже.
