# Контракт инициализации — Nonograms

**Дата:** 2026-08-17  
**Статус:** обязателен для всех агентов этой инициализации  
**Язык документов:** русский. Идентификаторы кода: английский.

Этот файл — временный источник правды, чтобы параллельные агенты не разъехались. После инициализации его не удалять: на него ссылаются ADR и TECHSPEC.

## Продукт

- Рабочее имя: **Nonograms**
- Каталог: `/Users/ruslan.h/RiderProjects/self/nonograms`
- Аналог: Nonograms Katana (японские кроссворды / nonogram / picross)
- Суть: это **приложение-головоломка**, не игровой движок. Каталог кроссвордов, покраска клеток, валидация линий, сохранение прогресса.
- Целевая платформа: Android (APK/AAB). v0 инициализации — **чистый домен + CLI на десктопе**. UI и Android — следующие этапы, не в коде v0.

## Стек (зафиксировано)

| Вопрос | Решение | Не делать |
|---|---|---|
| Язык | **Rust**, edition 2024, toolchain stable (локально 1.97.1) | C++, Go, .NET/Avalonia, Unity, Godot |
| Почему не C++ | Нет выигрыша по FPS/весу для сетки и проверки линий; выше риск UB | NDK/Qt «на всякий случай» |
| Почему не Avalonia | UI-фреймворк .NET тяжелее по APK; для этой задачи не нужен | Смешивать .NET и Rust |
| UI позже | **Slint** (декларативный UI, есть Android) | Bevy, egui как основной прод-UI, игровые движки |
| Ошибки | `thiserror` в `nonograms-core`, `anyhow` в `nonograms-cli` | `unwrap()` в прод-коде |
| Сериализация v0 | свой текстовый формат `.nonogram`, без serde в core | JSON/SQLite в v0 |
| Подпись APK | свой keystore через `keytool`, лицензия не нужна | Платный «сертификат подписи» |
| Play | AAB, разовый аккаунт ~$25 — только если публикуем в Play | Путать подпись и лицензию магазина |

## Структура репозитория

```
nonograms/
  Cargo.toml                 # virtual workspace, resolver = "3"
  rustfmt.toml
  .gitignore
  AGENTS.md
  CLAUDE.md
  README.md
  PRD.md
  TECHSPEC.md
  BACKLOG.md
  ROADMAP.md
  TESTING.md
  CHANGELOG.md
  ADR/001-rust-over-cpp.md
  ADR/002-app-not-engine.md
  ADR/003-workspace-and-crates.md
  docs/DECISION.md           # человекочитаемый выбор стека
  docs/ANDROID.md            # APK/AAB, подпись, упаковка
  docs/PUZZLE-FORMAT.md
  docs/INIT-CONTRACT.md      # этот файл
  puzzles/*.nonogram
  crates/nonograms-core/     # библиотека, без UI
  crates/nonograms-cli/      # тонкий бинарь для проверки домена
  tasks/
  .cursor/rules/*.mdc
  .cursor/skills/nonograms-domain/SKILL.md
```

Не создавать: Android NDK-проект, Slint-окна, вложенный `.git`, секреты, keystore.

## Доменный API v0 (имена обязательны)

Crate `nonograms-core`, модули плоские: `cell.rs`, `board.rs`, `puzzle.rs`, `clues.rs`, `check.rs`, `error.rs`, `format.rs`.

```rust
pub enum Cell { Empty, Filled, Marked }

pub enum Stroke { Fill, Mark, Clear }

pub struct PuzzleId(/* opaque, From<&str> / Display */);

pub struct Puzzle {
    // width/height: 1..=50
    // row_clues: Vec<Vec<u8>> длина == height
    // col_clues: Vec<Vec<u8>> длина == width
    // solution: packed bits, 1 = клетка должна быть Filled
}

pub struct Board { /* width, height, cells: Vec<Cell> row-major */ }

pub enum LineStatus {
    Incomplete,
    Satisfied,      // серии Filled точно равны подсказкам
    Contradiction,  // уже невозможно удовлетворить подсказки
}

pub enum SolveStatus {
    InProgress,
    Solved,
    HasMistakes, // есть Filled там, где в решении пусто
}
```

Правила:

- `Puzzle::from_solution(id, width, height, solution_bits)` вычисляет подсказки из решения. Невалидная геометрия → `Error`.
- `Board::new_empty(width, height)`, `set_cell(x, y, Stroke)`, `paint_line` (включительный отрезок по горизонтали **или** вертикали, не диагональ).
- Решено: каждая клетка с `1` в решении — `Filled`, ни одной лишней `Filled`. `Marked` на пустых клетках решения допустим.
- Ошибка линии: слишком длинная серия, слишком много заполненных, серии не могут совпасть с подсказками даже при дозаполнении.
- Пустая подсказка (пустая линия) кодируется как пустой `Vec` (не `[0]`).
- Координаты: `u8`, `(0,0)` — левый верх, x вправо, y вниз.
- Ошибки: lowercase, без точки в конце (`thiserror`).
- `unsafe` запрещён (`forbid` на workspace).
- Тесты: `#[cfg(test)] mod tests` в том же файле; имена `verb_condition_expected`.

## Формат `puzzles/*.nonogram`

```
# plus: крест 5x5
5x5
..#..
..#..
#####
..#..
..#..
```

Первая значащая строка: `{width}x{height}`. Далее ровно `height` строк длины `width`: `.` пусто, `#` закрашено. Подсказки **не** хранятся — считаются из решения. Это и есть «минимальный вид».

Эталонные файлы: `plus-5x5.nonogram` (крест), `empty-1x1.nonogram`, `full-3x3.nonogram`.

## CLI v0

`nonograms-cli`:

- `nonograms-cli show <path>` — размер, подсказки, решение
- `nonograms-cli check <path>` — пустая доска → InProgress; доска=решение → Solved
- `nonograms-cli demo <path>` — закрасить решение на доске, напечатать `solved`

`main.rs` тонкий, логика в `nonograms-core`. CLI использует `anyhow`.

## Workspace Cargo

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

Release-профиль: `lto = "thin"`, `codegen-units = 1`, `strip = true` (не `panic = abort` в v0 — удобнее тесты).

## Документы: стиль как english-cards

- Заголовок, версия 0.1, дата 17.08.2026
- Источники правды в AGENTS.md: AGENTS → TECHSPEC → PRD → ROADMAP/BACKLOG → ADR → CHANGELOG
- BACKLOG: этапы с чекбоксами, id вида `[INIT]-[001]`, DOD у каждой задачи
- INIT-001..INIT-00N: то, что реально сделано в этой инициализации, отметить `[x]`
- Комментарии в `.rs`: только «почему», на английском, коротко
- Не писать секреты, не выдумывать бренд/иконки/монетизацию в v0

## Границы файлов агентов

Каждый агент пишет ТОЛЬКО свои пути. Не трогать чужие файлы, не переписывать этот контракт.
