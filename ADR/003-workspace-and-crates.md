# ADR-003: Workspace и разделение crates

**Версия:** 0.1  
**Дата:** 17.08.2026  
**Статус:** Принято

Связанные документы: [DECISION.md](../docs/DECISION.md), [INIT-CONTRACT.md](../docs/INIT-CONTRACT.md), [ADR-001](001-rust-over-cpp.md), [ADR-002](002-app-not-engine.md).

## Контекст

Язык - Rust ([ADR-001](001-rust-over-cpp.md)). Продукт - приложение без игрового движка ([ADR-002](002-app-not-engine.md)). v0 - домен и CLI, без Android и без Slint.

Нужно разложить код так, чтобы ядро головоломки не знало про аргументы командной строки, файловую обвязку CLI и будущий UI. Иначе проверка линий окажется в `main`, а Android потом потянет за собой CLI.

## Решение

1. **Virtual workspace в корне.** Resolver 3. Состав v0: `crates/nonograms-core` и `crates/nonograms-cli`. Общие поля пакета: версия 0.1.0, edition 2024, лицензия MIT, `rust-version` 1.85.

2. **`nonograms-core` - библиотека домена, без UI.** Плоские модули: `cell`, `board`, `puzzle`, `clues`, `check`, `error`, `format`. Нет зависимости на Slint, Android, CLI-парсер, serde в v0. Сериализация v0 - свой текстовый формат `.nonogram`. Ошибки через `thiserror`, тексты lowercase без точки в конце.

3. **`nonograms-cli` - тонкий бинарь.** Команды `show`, `check`, `demo`. Логика в core, `main` только разбирает аргументы и печатает. Ошибки через `anyhow`.

4. **Домен не зависит от UI.** Будущий Slint/Android - отдельный crate (не в v0). Он будет вызывать core, а не наоборот. Core не импортирует окна, виджеты, Activity.

5. **Линты workspace.** `unsafe_code = forbid`, clippy `unwrap_used = deny`. В прод-коде без `unwrap()`.

## Последствия

- Первый проверяемый артефакт v0 - CLI на десктопе, который гоняет тот же домен, что позже пойдёт в Android.
- Тесты живут в core (`#[cfg(test)]` в том же файле), CLI не дублирует правила линий.
- Добавление UI не требует ломать API доски и подсказок: меняется граница приложения, не сетка.
- JSON, SQLite и serde в core откладываются. Смена формата хранения - отдельный ADR.
- Состав workspace в v0 не расширяем «про запас» (нет crate под NDK, Slint, ассеты движка).
