# CLAUDE.md

Правила для агентов в репозитории **Nonograms**. Полные инварианты, порядок работ и DoD — в [AGENTS.md](AGENTS.md).

**Версия:** 0.1  
**Дата:** 17.08.2026

## Язык

Всегда отвечай пользователю на русском. Документы — русский. Идентификаторы кода — английский. Комментарии в `.rs` — английский, только «почему».

## Продукт и стек

Приложение-головоломка (японские кроссворды / nonogram), не игровой движок.

- Rust, edition 2024, toolchain stable
- Workspace: `nonograms-core` (домен без UI) + `nonograms-cli`
- Формат: `puzzles/*.nonogram`
- Ошибки: `thiserror` в core, `anyhow` в CLI; без `unwrap` в core; `unsafe` forbid
- UI позже: Slint; Android — APK/AAB, подпись своим keystore (не лицензия)
- Не добавлять: Unity, Godot, Bevy, .NET, C++, Go

## Команды

```bash
cargo fmt
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p nonograms-cli -- show puzzles/plus-5x5.nonogram
```

## Порядок работы

Задачи из BACKLOG.md строго по порядку. После работы обновить CHANGELOG.md, при необходимости ADR. Не коммитить без явной просьбы пользователя.
