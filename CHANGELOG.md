# Changelog

Все значимые изменения проекта документируются в этом файле.

Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/),
проект следует [Semantic Versioning](https://semver.org/lang/ru/).

## [Unreleased]

### Добавлено

- Крейт `nonograms-app`: Slint UI (сетка, покраска, крестик, drag, три кроссворда)
- Сборка APK `arm64-v8a` через `cargo apk` для Samsung Galaxy S25 Ultra (16 KiB pages, NDK r28.2)
- Скрипты `scripts/android-env.sh` и `scripts/install-android-sdk.sh`
- GitHub Actions: signed APK и rolling release `apk`; кнопка «Обновить» читает `latest.json`
- ADR-004: эталонное устройство S25 Ultra
- ADR-005: раздача APK через GitHub Releases

## [0.1.0] — 2026-08-17

### Добавлено

- Инициализация Cargo workspace (`resolver = "3"`): крейты `nonograms-core` и `nonograms-cli`
- Домен японского кроссворда: клетки, доска, подсказки, проверка линий и статуса решения, текстовый формат `.nonogram`
- CLI: команды `show`, `check`, `demo`
- Документы: PRD, TECHSPEC, AGENTS, ROADMAP, BACKLOG, TESTING, ADR, описание стека, Android и формата кроссворда
- Правила агентов: `.cursor/rules` и скилл `nonograms-domain`
