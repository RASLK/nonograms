# Nonograms

**Версия:** 0.1  
**Дата:** 17.08.2026

Приложение для японских кроссвордов (nonogram / picross), по духу близкое к Nonograms Katana: каталог кроссвордов, покраска клеток, проверка линий, сохранение прогресса. Это **приложение-головоломка**, не игровой движок.

Сейчас: домен + CLI + **Slint UI**. На телефон: скачать APK с [GitHub Releases](https://github.com/RASLK/nonograms/releases/latest) и установить (sideload, arm64, 16 KiB pages).

## Стек

| Слой | Решение |
|------|---------|
| Язык | Rust, edition 2024, toolchain stable |
| Домен | крейт `nonograms-core` |
| CLI | крейт `nonograms-cli` |
| UI | крейт `nonograms-app` (Slint, десктоп и Android) |
| Телефон | Galaxy S25 Ultra, APK `arm64-v8a` |

## Требования

- [Rust](https://rustup.rs/) stable **через rustup** (не Homebrew `rustc` — у него нет Android-target)
- Для установки на телефон: APK с GitHub Releases, см. [docs/ANDROID.md](./docs/ANDROID.md)
- Локальная сборка APK (необязательно): JDK 21, Android SDK + NDK r28.2, `cargo-apk`

## Команды

Из корня репозитория:

```bash
cargo test --workspace

cargo run -p nonograms-cli -- show puzzles/plus-5x5.nonogram
cargo run -p nonograms-app

# Поставить на S25 Ultra: скачать nonograms.apk из GitHub Releases
# Локальная сборка APK (необязательно):
source scripts/android-env.sh
cargo apk build -p nonograms-app --lib --target aarch64-linux-android --release
adb install -r target/release/apk/nonograms.apk
```

| Команда | Что делает |
|---------|------------|
| `show <path>` | размер, подсказки, решение |
| `check <path>` | пустая доска → `InProgress`; доска = решение → `Solved` |
| `demo <path>` | закрасить решение на доске, напечатать `solved` |

## Структура каталогов

```
nonograms/
├── crates/
│   ├── nonograms-core/     # домен: доска, подсказки, проверка
│   ├── nonograms-cli/      # тонкий бинарь поверх core
│   └── nonograms-app/      # Slint: десктоп + Android APK
├── puzzles/                # кроссворды в формате .nonogram
├── ADR/                    # архитектурные решения
├── docs/                   # стек, Android, формат файла
├── tasks/                  # отчёты по задачам бэклога
├── .cursor/                # правила и скиллы агентов
├── Cargo.toml              # virtual workspace
├── AGENTS.md
├── PRD.md
├── TECHSPEC.md
├── BACKLOG.md
├── ROADMAP.md
├── TESTING.md
└── CHANGELOG.md
```

## Документация

- [PRD.md](./PRD.md) — продуктовые требования
- [TECHSPEC.md](./TECHSPEC.md) — техническая спецификация
- [AGENTS.md](./AGENTS.md) — правила агентов и источники правды
- [docs/DECISION.md](./docs/DECISION.md) — выбор стека
- [docs/ANDROID.md](./docs/ANDROID.md) — скачать APK с GitHub, подпись, 16 KiB
- [docs/PUZZLE-FORMAT.md](./docs/PUZZLE-FORMAT.md) — формат `.nonogram`
- [ADR/](./ADR/) — архитектурные решения

## Лицензия

[MIT](./LICENSE)
