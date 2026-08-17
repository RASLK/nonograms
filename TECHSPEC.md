# TECHSPEC: Nonograms

**Версия:** 0.1  
**Дата:** 17.08.2026  
**Источник:** [docs/INIT-CONTRACT.md](docs/INIT-CONTRACT.md)

Порядок источников правды: AGENTS.md → TECHSPEC.md → PRD.md → ROADMAP.md / BACKLOG.md → ADR → CHANGELOG.md.

---

## 1. Overview

### Цель

**Nonograms** — приложение-головоломка (японские кроссворды / nonogram / picross), не игровой движок. Игрок красит клетки сетки по числовым подсказкам строк и столбцов; домен проверяет линии и статус решения.

v0 — **чистый домен + CLI на десктопе**. Каталог, UI и Android — следующие этапы. Целевая платформа продукта — Android (APK/AAB); упаковка, подпись и AAB описаны отдельно в [docs/ANDROID.md](docs/ANDROID.md) и **не входят в реализацию v0**.

### Границы

- **В объёме:** библиотека `nonograms-core` (модель, подсказки, проверка, текстовый формат `.nonogram`) и тонкий бинарь `nonograms-cli` (`show` / `check` / `demo`).
- **Вне объёма:** Slint, Android NDK, окна, serde, JSON, SQLite, сохранение прогресса, магазин кроссвордов, подпись APK, бренд и монетизация.

### Термины

- **Puzzle** — каноническое описание кроссворда: размер, подсказки, упакованное решение.
- **Board** — текущая сетка игрока (`Empty` / `Filled` / `Marked`).
- **Clues (подсказки)** — серии закрашенных клеток по строкам и столбцам; в файле не хранятся, считаются из решения.
- **Stroke** — действие над клеткой: закрасить, пометить, очистить.

### Трассировка на контракт

- Стек: Rust, edition 2024, virtual workspace, resolver 3.
- Доменный API: `Cell`, `Stroke`, `Puzzle`, `Board`, `LineStatus`, `SolveStatus`.
- Формат: `puzzles/*.nonogram`.
- CLI: `show`, `check`, `demo`.
- Ошибки: `thiserror` в core, `anyhow` в CLI; `unsafe` запрещён.

---

## 2. Scope

### In scope

- Virtual Cargo workspace: члены `crates/nonograms-core`, `crates/nonograms-cli`.
- Домен: создание пазла из решения, пустая доска, `set_cell`, `paint_line` (горизонталь или вертикаль), статус линии и статус решения.
- Парсер/писатель минимального текстового формата `.nonogram` без serde.
- Не менее трёх фикстур: `puzzles/plus-5x5.nonogram`, `puzzles/empty-1x1.nonogram`, `puzzles/full-3x3.nonogram`.
- CLI для ручной и скриптовой проверки домена на десктопе.

### Out of scope (v0)

- UI на **Slint**, Android-окно, APK/AAB, keystore, Play Console — см. [docs/ANDROID.md](docs/ANDROID.md).
- serde, JSON, SQLite и любое иное хранилище прогресса.
- Игровой движок, Bevy, egui как прод-UI, NDK/Qt, .NET/Avalonia.
- Каталог кроссвордов в приложении, облако, аккаунты, монетизация, иконки/бренд.

### Assumptions

- Toolchain: stable Rust (локально 1.97.1), `rust-version = "1.85"`.
- Один процесс CLI; домен — чистая библиотека без I/O кроме разбора строки/файла в `format`.
- Подсказки всегда выводятся из битовой маски решения; файл хранит только «минимальный вид» сетки.
- Размер сетки v0: ширина и высота в диапазоне `1..=50`.

---

## 3. Architecture

### Вариант

Virtual workspace из двух крейтов. `nonograms-core` — единственный носитель правил. `nonograms-cli` — тонкая оболочка: разбор argv, чтение файла, печать; доменная логика в core.

Позже UI (Slint / Android) подключается **к тому же** `nonograms-core`, не к CLI и не копируя правила.

```mermaid
flowchart LR
  CLI["nonograms-cli"] --> Core["nonograms-core"]
  UI["Slint / Android UI — позже"] --> Core
```

Зависимости: CLI → core. Core не зависит от CLI, Slint, Android. UI v0 отсутствует.

### Основные потоки

- **Загрузка пазла:** путь к `.nonogram` → разбор формата → `Puzzle` (подсказки из решения).
- **show:** загрузить `Puzzle` → напечатать размер, подсказки, сетку решения.
- **check:** загрузить `Puzzle` → пустая `Board` должна дать `SolveStatus::InProgress`; доска, совпадающая с решением (все `1` → `Filled`, лишних `Filled` нет) → `SolveStatus::Solved`.
- **demo:** загрузить `Puzzle` → закрасить решение на доске → напечатать `solved`.
- **Ход игрока (API core, без UI):** `Stroke` на клетку или `paint_line` по оси → пересчёт `LineStatus` / `SolveStatus`.

### Workspace Cargo

```toml
[workspace]
resolver = "3"
members = ["crates/nonograms-core", "crates/nonograms-cli"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
rust-version = "1.85"

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
```

Release-профиль: `lto = "thin"`, `codegen-units = 1`, `strip = true`. В v0 **не** задавать `panic = abort` — удобнее тесты.

---

## 4. Data Model

Имена типов обязательны. Сериализация в JSON/SQLite **не** используется.

### `Cell`

Состояние клетки доски:

| Вариант | Смысл |
|---|---|
| `Empty` | не тронута |
| `Filled` | закрашена |
| `Marked` | помечена как пустая (крестик / точка) |

### `Stroke`

Действие над клеткой: `Fill`, `Mark`, `Clear`.

### `PuzzleId`

Непрозрачный идентификатор. `From<&str>` / `Display`. Не доменная сетка и не путь файла.

### `Puzzle`

- `width` / `height`: `u8`, диапазон `1..=50`.
- `row_clues: Vec<Vec<u8>>` — длина равна `height`.
- `col_clues: Vec<Vec<u8>>` — длина равна `width`.
- `solution` — упакованные биты, `1` = клетка **должна** быть `Filled`.

Конструктор: `Puzzle::from_solution(id, width, height, solution_bits)` считает подсказки из решения. Невалидная геометрия → `Error`.

Пустая подсказка (линия без закрашенных) кодируется как **пустой** `Vec`, не как `[0]`.

### `Board`

- `width`, `height`, `cells: Vec<Cell>` в порядке row-major.
- `Board::new_empty(width, height)`.
- `set_cell(x, y, Stroke)`.
- `paint_line` — включительный отрезок по **горизонтали или вертикали**, не диагональ.

Координаты: `u8`, `(0,0)` — левый верх, x вправо, y вниз.

### `LineStatus`

Статус одной строки или столбца относительно подсказок:

| Вариант | Правило |
|---|---|
| `Incomplete` | ещё можно привести линию к подсказкам, серии `Filled` пока не совпали точно |
| `Satisfied` | серии `Filled` **точно** равны подсказкам |
| `Contradiction` | уже невозможно удовлетворить подсказки |

Противоречие линии включает: слишком длинную серию `Filled`, слишком много закрашенных, набор серий, который не может совпасть с подсказками даже при дозаполнении оставшихся `Empty`.

### `SolveStatus`

Статус всей доски относительно решения пазла:

| Вариант | Правило |
|---|---|
| `InProgress` | нет лишних `Filled` относительно решения и ещё не все обязательные клетки закрашены |
| `Solved` | каждая клетка с `1` в решении — `Filled`, **ни одной** лишней `Filled` |
| `HasMistakes` | есть `Filled` там, где в решении пусто |

`Marked` на клетках, которые в решении пустые, **допустим** и не мешает `Solved`. `Marked` на клетке, которая должна быть `Filled`, означает, что эта клетка ещё не `Filled` — доска не `Solved` (это незавершённость, не `HasMistakes`, пока нет лишних `Filled`).

### Формат `.nonogram`

Файлы в `puzzles/`. Подсказки в файле **не** хранятся.

```
# комментарии с #, пустые строки игнор
5x5
.#.#.
#####
.#.#.
#####
.#.#.
```

- Первая значащая строка: `{width}x{height}`.
- Далее ровно `height` строк длины `width`: `.` — пусто в решении, `#` — закрашено.
- Это и есть минимальный вид сетки; `Puzzle` восстанавливает подсказки из `#`.

---

## 5. Modules

Плоские модули `nonograms-core` (имена файлов обязательны):

| Модуль | Ответственность |
|---|---|
| `cell.rs` | `Cell`, `Stroke` |
| `puzzle.rs` | `PuzzleId`, `Puzzle`, `from_solution` |
| `board.rs` | `Board`, `set_cell`, `paint_line` |
| `clues.rs` | вычисление серий подсказок из битовой маски / линии |
| `check.rs` | `LineStatus`, `SolveStatus`, проверка линии и доски |
| `format.rs` | разбор и (при необходимости) печать `.nonogram` |
| `error.rs` | доменные ошибки на `thiserror` |

`nonograms-cli`: тонкий `main.rs`. Команды:

| Команда | Поведение |
|---|---|
| `nonograms-cli show <path>` | размер, подсказки, решение |
| `nonograms-cli check <path>` | пустая доска → `InProgress`; доска = решение → `Solved` |
| `nonograms-cli demo <path>` | закрасить решение на доске, напечатать `solved` |

CLI читает файл, вызывает core, печатает результат. Разбор флагов и I/O — в CLI; правила сетки — только в core.

Публичный API core — типы и функции из раздела 4. Отдельного HTTP/IPC нет.

---

## 6. Errors

### Политика крейтов

| Крейт | Библиотека | Правило |
|---|---|---|
| `nonograms-core` | **`thiserror`** | типизированные ошибки домена и формата |
| `nonograms-cli` | **`anyhow`** | контекст у границ процесса (файл не найден, печать) |

В прод-коде **не** использовать `unwrap()` / `expect()` (clippy `unwrap_used = "deny"`). Тесты могут паниковать явно.

### Текст ошибок (`thiserror`)

Сообщения: **lowercase**, **без точки в конце**. Пример духа: `invalid puzzle geometry`, не `Invalid puzzle geometry.`.

### Классы ошибок (без serde)

- Невалидная геометрия: размер вне `1..=50`, несовпадение длины подсказок/битов с шириной×высотой.
- Выход координат за сетку; диагональ в `paint_line`.
- Разбор `.nonogram`: нет строки размера, мусор в сетке, неверная длина строки, число строк ≠ `height`.
- Ошибки CLI-обёртки (`anyhow`): I/O, неизвестная команда — с контекстом пути.

Core **не** подключает serde и **не** ходит в БД.

---

## 7. Testing

- Юнит-тесты: `#[cfg(test)] mod tests` **в том же файле**, что и код.
- Имена тестов: `verb_condition_expected` (например `from_solution_empty_row_yields_empty_clue`).
- Покрыть: геометрию `Puzzle`, пустые подсказки как `Vec::new()`, `paint_line` только по осям, `Satisfied` / `Contradiction`, `Solved` / `HasMistakes` / `InProgress`, допуск `Marked` на пустых клетках решения, парсер `.nonogram` (комментарии, пустые строки).
- Приёмка CLI: `check` на фикстурах даёт `InProgress` для пустой доски и `Solved` для полного решения; `demo` печатает `solved`.
- `unsafe` нет (`forbid` на workspace). Сборка: `cargo test` по workspace.

Отдельный Android/UI-тест в v0 не требуется.

---

## 8. NFR

- **Язык и сборка:** Rust, edition **2024**, workspace **resolver = "3"**, `rust-version = "1.85"`, лицензия MIT. Virtual workspace, не один пакет с бинарём внутри.
- **Безопасность памяти:** `unsafe_code = "forbid"` на workspace. Нет FFI в v0.
- **Корректность:** правила `Solved` / `HasMistakes` / `Contradiction` — источник истины для UI позже; CLI только демонстрирует их.
- **Производительность v0:** сетка до 50×50; явных SLA нет. Release: thin LTO, один codegen-unit, strip символов.
- **Совместимость данных:** только `.nonogram` как в разделе 4. Не вводить JSON/SQLite «на вырост».
- **Наблюдаемость:** CLI печатает человекочитаемый результат команд; метрики/логи-сервис не нужны.
- **Переносимость:** core без платформенного кода, чтобы позже тот же крейт линковать в Slint/Android ([docs/ANDROID.md](docs/ANDROID.md)).
- **Поддерживаемость:** комментарии в `.rs` — только «почему», на английском, коротко. Идентификаторы кода — английские; этот документ — на русском.

---

*Конец TECHSPEC. Документ достаточен для реализации core и CLI v0 без serde/SQLite и без Android/Slint.*
