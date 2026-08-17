---
name: nonograms-domain
description: Домен японских кроссвордов (nonogram): клетки, доска, подсказки, валидация линий, формат .nonogram. Применять при изменении crates/nonograms-core, парсера, проверки решения или формата пазлов.
---

# Домен японских кроссвордов

## Когда применять

Перед правками в `crates/nonograms-core`, парсере `.nonogram`, проверке линии/решения или каталоге `puzzles/`. Источник правды: `docs/INIT-CONTRACT.md`, затем `TECHSPEC.md`.

Не применять для UI (Slint, Android) и упаковки APK — это не v0 core.

## Инварианты

Модули crate плоские: `cell.rs`, `board.rs`, `puzzle.rs`, `clues.rs`, `check.rs`, `error.rs`, `format.rs`.

### Cell

`Empty` — нетронутая; `Filled` — закрашена; `Marked` — «точно пусто».

### Stroke

`Fill` → `Filled`; `Mark` → `Marked`; `Clear` → `Empty`.

### Puzzle и Board

- Ширина/высота: `1..=50`.
- `row_clues.len() == height`, `col_clues.len() == width`.
- `solution`: packed bits, `1` = клетка должна быть `Filled`.
- `Puzzle::from_solution(id, width, height, solution_bits)` считает подсказки из решения; невалидная геометрия → `Error`.
- Пустая линия — пустой `Vec`, не `[0]`.
- `Board`: `cells` row-major; `new_empty`; `set_cell(x, y, Stroke)`; `paint_line` — включительный отрезок только по горизонтали или вертикали.
- Координаты: `u8`, `(0,0)` — левый верх, x вправо, y вниз.
- `PuzzleId` — opaque, `From<&str>` / `Display`.

### LineStatus

- `Incomplete` — подсказки ещё можно удовлетворить.
- `Satisfied` — серии `Filled` точно равны подсказкам.
- `Contradiction` — уже невозможно: слишком длинная серия, слишком много заполненных, серии не совпадут даже при дозаполнении.

### SolveStatus

- `InProgress` — не решено и нет лишних `Filled`.
- `Solved` — каждая клетка с `1` в решении `Filled`, ни одной лишней `Filled`. `Marked` на пустых клетках решения допустим.
- `HasMistakes` — есть `Filled` там, где в решении пусто.

### Ошибки

`thiserror` в core; сообщения lowercase, без точки в конце. `unsafe` запрещён (`forbid` на workspace). `unwrap()` в прод-коде запрещён.

## Формат `.nonogram`

```
# plus: крест 5x5
5x5
..#..
..#..
#####
..#..
..#..
```

Первая значащая строка: `{width}x{height}`. Далее ровно `height` строк длины `width`: `.` пусто, `#` закрашено. Подсказки не хранятся — считаются из решения.

Эталон: `puzzles/plus-5x5.nonogram`, `empty-1x1.nonogram`, `full-3x3.nonogram`.

## Запрет UI в core

`nonograms-core` — чистая библиотека: без Slint, Android, UI I/O. CLI (`nonograms-cli`, `anyhow`) тонкий: `show` / `check` / `demo`. Сериализация v0 — свой текст, без serde в core.

## Как тестировать

`#[cfg(test)] mod tests` в том же файле; имена `verb_condition_expected`.

Минимум: пустая доска → `InProgress`; доска = решение → `Solved`; лишний `Filled` → `HasMistakes`; `Marked` на пустых не мешает `Solved`; пустая подсказка (`Vec::new()`) vs `[0]`; `paint_line` отвергает диагональ; contradiction при серии длиннее подсказки; парсер игнорирует `#` и пустые строки, ловит несовпадение размера.

`cargo test -p nonograms-core`; CLI: `cargo run -p nonograms-cli -- check puzzles/plus-5x5.nonogram`.
