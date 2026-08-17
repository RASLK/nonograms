# [INIT]-[002] Домен nonograms-core

**Статус:** сделано в инициализации 2026-08-17  
**Дата:** 2026-08-17

## Результат

Библиотека `nonograms-core` без UI: плоские модули `cell`, `board`, `puzzle`, `clues`, `check`, `error`, `format`. Типы v0: `Cell`, `Stroke`, `PuzzleId`, `Puzzle`, `Board`, `LineStatus`, `SolveStatus`. Подсказки считаются из решения; пустая линия — `Vec::new()`, не `[0]`. Ошибки через `thiserror`, lowercase без точки.

## DoD

- [x] Имена API совпадают с `docs/INIT-CONTRACT.md`
- [x] Геометрия `1..=50`, координаты `u8`, `(0,0)` — левый верх
- [x] `paint_line` только горизонталь/вертикаль
- [x] `Solved`: все `1` закрашены, лишних `Filled` нет; `Marked` на пустых допустим
- [x] В core нет serde и UI

## Изменённые файлы

- `crates/nonograms-core/src/lib.rs`
- `crates/nonograms-core/src/cell.rs`
- `crates/nonograms-core/src/board.rs`
- `crates/nonograms-core/src/puzzle.rs`
- `crates/nonograms-core/src/clues.rs`
- `crates/nonograms-core/src/check.rs`
- `crates/nonograms-core/src/error.rs`
- `crates/nonograms-core/src/format.rs`

## ADR

`ADR/002-app-not-engine.md` — приложение-головоломка, не движок.
