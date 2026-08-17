# TESTING: Nonograms

**Версия:** 0.1  
**Дата:** 17.08.2026  
**Источники:** [TECHSPEC.md](./TECHSPEC.md), [docs/INIT-CONTRACT.md](./docs/INIT-CONTRACT.md), [BACKLOG.md](./BACKLOG.md)

---

## Команды (обязательны для v0)

Из корня репозитория:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Сборка: `cargo build --workspace`. Для проверки CLI не нужен TTY и не нужен ввод с клавиатуры.

APK на CI: `.github/workflows/apk.yml`. На телефоне проверять установку файла с GitHub Releases, не обязательный `adb`.

Workspace уже запрещает `unsafe` и clippy `unwrap_used`. В прод-коде `unwrap()` / `expect()` не использовать; в тестах — только если без этого нельзя и это явно тестовый код.

---

## Где лежат тесты

В `nonograms-core` тесты живут в том же файле, что и код:

```rust
#[cfg(test)]
mod tests {
    // ...
}
```

Имена: `verb_condition_expected` (например `parse_plus_file_yields_5x5`, `paint_line_diagonal_returns_error`).

Отдельный тестовый crate в v0 не обязателен. `nonograms-cli` — тонкая обёртка: его достаточно гонять командами ниже, без интерактивных сценариев.

---

## Что покрывать в `nonograms-core`

| Тема | Инвариант | Минимальные случаи |
|---|---|---|
| **parse** | `format`: комментарии `#`, пустые строки, `{w}x{h}`, ровно `h` строк по `w` символов `.`/`#` | валидные sample-файлы; обрезанная строка; лишняя строка; неизвестный символ; пустой файл |
| **clues** | `Puzzle::from_solution` считает серии; пустая линия → пустой `Vec`, не `[0]` | `empty-1x1`; `full-3x3`; `plus-5x5`; размер вне `1..=50` → ошибка |
| **paint_line** | включительный отрезок только по горизонтали **или** вертикали | ряд влево/вправо; столбец вверх/вниз; одна клетка; диагональ → ошибка; выход за край → ошибка |
| **contradiction** | `LineStatus::Contradiction`, если серии уже не могут совпасть с подсказками | слишком длинная серия; слишком много `Filled`; ранняя серия не на том месте |
| **solved** | все биты решения `1` — `Filled`, лишних `Filled` нет; `Marked` на пустых клетках решения допустим | пустая доска → `InProgress`; доска=решение → `Solved`; решение + крестики на фоне → всё ещё `Solved` |
| **mistakes** | `HasMistakes`, если есть `Filled` там, где в решении пусто | одна лишняя закраска; лишняя + недокрашенное решение |

`LineStatus::Satisfied` vs `Incomplete` тоже нужны: точное совпадение серий и «ещё можно докрасить».

Ошибки (`thiserror`): lowercase, без точки в конце. Имеет смысл один тест на стабильность текста ключевых вариантов, чтобы CLI и будущий UI не разъехались.

---

## CLI: без интерактива

Бинарник не спрашивает «нажмите Enter» и не читает клетки с stdin. Аргументы:

```bash
cargo run -p nonograms-cli -- show puzzles/plus-5x5.nonogram
cargo run -p nonograms-cli -- check puzzles/plus-5x5.nonogram
cargo run -p nonograms-cli -- demo puzzles/plus-5x5.nonogram
```

Ожидание v0:

- `show` — размер, подсказки, решение (не зависает).
- `check` — пустая доска → `InProgress`; логика «доска=решение → Solved» проверяется в core и в `demo`.
- `demo` — закрашивает решение, печатает `solved`, код выхода 0.

Автотест CLI, если появится: `std::process::Command` с аргументами и разбор stdout, без псевдо-TTY. Ручной чек-лист с диалогами не нужен.

---

## Sample-фикстуры

Минимум: `puzzles/plus-5x5.nonogram`, `puzzles/empty-1x1.nonogram`, `puzzles/full-3x3.nonogram`. Тесты parse/clues должны читать эти файлы или эквивалентные строки, чтобы формат на диске не разошёлся с парсером.

---

## Позже (не v0)

| Когда | Что добавить |
|---|---|
| v0.2 | round-trip сохранения прогресса; генератор: seed стабилен, выход парсится |
| v0.3 | не подменять core UI-тестами; drag сводится к `paint_line` |
| v1.0 | установка APK arm64 — ручной прогон по `docs/ANDROID.md`, не `cargo test` |

---

## Критерий приёмки инициализации

- [x] `cargo test --workspace` проходит
- [x] clippy с `-D warnings` чистый
- [x] `cargo fmt --all -- --check` чистый
- [x] покрыты parse, clues, paint_line, contradiction, solved, mistakes
- [x] CLI `show`/`check`/`demo` работают без интерактива на sample-пазлах
