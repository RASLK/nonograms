//! Slint shell around `nonograms-core`. Domain rules stay in the library.
#![allow(unsafe_code)] // `android_main` must be exported for the NDK activity.
#![allow(clippy::unwrap_used)]

use std::cell::RefCell;
use std::rc::Rc;

use anyhow::{Context, Result, bail};
use nonograms_core::{Board, Cell, Puzzle, SolveStatus, Stroke, parse, solve_status};
use slint::{ModelRc, SharedString, VecModel};

mod update;

slint::include_modules!();

const FIXTURES: &[(&str, &str)] = &[
    (
        "plus-5x5",
        include_str!("../../../puzzles/plus-5x5.nonogram"),
    ),
    (
        "empty-1x1",
        include_str!("../../../puzzles/empty-1x1.nonogram"),
    ),
    (
        "full-3x3",
        include_str!("../../../puzzles/full-3x3.nonogram"),
    ),
];

struct Game {
    puzzle: Puzzle,
    board: Board,
    stroke: Stroke,
    drag_origin: Option<(u8, u8)>,
    puzzle_index: usize,
}

impl Game {
    fn load(puzzle_index: usize) -> Result<Self> {
        let Some((id, text)) = FIXTURES.get(puzzle_index) else {
            bail!("puzzle index out of range");
        };
        let puzzle = parse(text, *id).with_context(|| format!("parse {id}"))?;
        let board = Board::new_empty(puzzle.width(), puzzle.height()).context("empty board")?;
        Ok(Self {
            puzzle,
            board,
            stroke: Stroke::Fill,
            drag_origin: None,
            puzzle_index,
        })
    }

    fn apply(&mut self, x: i32, y: i32) {
        let Ok(x) = u8::try_from(x) else {
            return;
        };
        let Ok(y) = u8::try_from(y) else {
            return;
        };
        let _ = self.board.set_cell(x, y, self.stroke);
    }

    fn drag_to(&mut self, x: i32, y: i32) {
        let Ok(x) = u8::try_from(x) else {
            return;
        };
        let Ok(y) = u8::try_from(y) else {
            return;
        };
        let Some((x0, y0)) = self.drag_origin else {
            return;
        };
        let _ = self.board.paint_line(x0, y0, x, y, self.stroke);
    }
}

fn format_clue(clue: &[u8]) -> SharedString {
    if clue.is_empty() {
        return SharedString::from("·");
    }
    let text = clue
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    SharedString::from(text)
}

fn format_row_clue(clue: &[u8]) -> SharedString {
    if clue.is_empty() {
        return SharedString::from("·");
    }
    let text = clue.iter().map(u8::to_string).collect::<Vec<_>>().join(" ");
    SharedString::from(text)
}

fn status_text(status: SolveStatus) -> SharedString {
    SharedString::from(match status {
        SolveStatus::InProgress => "В процессе",
        SolveStatus::Solved => "Решено",
        SolveStatus::HasMistakes => "Есть ошибки",
    })
}

fn cell_state(cell: Cell) -> i32 {
    match cell {
        Cell::Empty => 0,
        Cell::Filled => 1,
        Cell::Marked => 2,
    }
}

fn stroke_from_tool(tool: i32) -> Stroke {
    match tool {
        1 => Stroke::Mark,
        2 => Stroke::Clear,
        _ => Stroke::Fill,
    }
}

fn tool_from_stroke(stroke: Stroke) -> i32 {
    match stroke {
        Stroke::Fill => 0,
        Stroke::Mark => 1,
        Stroke::Clear => 2,
    }
}

fn sync_ui(window: &MainWindow, game: &Game) -> Result<()> {
    let width = game.puzzle.width();
    let height = game.puzzle.height();
    window.set_puzzle_name(SharedString::from(game.puzzle.id().to_string()));
    window.set_columns(i32::from(width));
    window.set_tool(tool_from_stroke(game.stroke));
    window.set_puzzle_index(i32::try_from(game.puzzle_index).unwrap_or(0));
    window.set_status_text(status_text(solve_status(&game.puzzle, &game.board)?));

    let col_clues: Vec<SharedString> = game
        .puzzle
        .col_clues()
        .iter()
        .map(|clue| format_clue(clue))
        .collect();
    window.set_col_clues(ModelRc::new(VecModel::from(col_clues)));

    let row_clues: Vec<SharedString> = game
        .puzzle
        .row_clues()
        .iter()
        .map(|clue| format_row_clue(clue))
        .collect();
    window.set_row_clues(ModelRc::new(VecModel::from(row_clues)));

    let mut cells = Vec::with_capacity(usize::from(width) * usize::from(height));
    for y in 0..height {
        for x in 0..width {
            cells.push(cell_state(game.board.cell(x, y)?));
        }
    }
    window.set_cells(ModelRc::new(VecModel::from(cells)));
    Ok(())
}

/// Run the window until it is closed.
///
/// # Errors
///
/// Returns an error if a fixture cannot be parsed or the window cannot start.
pub fn run_app() -> Result<()> {
    let game = Rc::new(RefCell::new(Game::load(0)?));
    let window = MainWindow::new().context("create MainWindow")?;

    let ids: Vec<SharedString> = FIXTURES
        .iter()
        .map(|(id, _)| SharedString::from(*id))
        .collect();
    window.set_puzzle_ids(ModelRc::new(VecModel::from(ids)));
    window.set_version_label(SharedString::from(format!(
        "сборка {}",
        update::local_version_code()
    )));
    window.set_update_text(SharedString::from(""));
    sync_ui(&window, &game.borrow())?;

    window.on_tool_selected({
        let game = Rc::clone(&game);
        let window = window.as_weak();
        move |tool| {
            game.borrow_mut().stroke = stroke_from_tool(tool);
            if let Some(window) = window.upgrade() {
                window.set_tool(tool);
            }
        }
    });

    window.on_puzzle_selected({
        let game = Rc::clone(&game);
        let window = window.as_weak();
        move |index| {
            let Ok(index) = usize::try_from(index) else {
                return;
            };
            let Ok(next) = Game::load(index) else {
                return;
            };
            *game.borrow_mut() = next;
            if let Some(window) = window.upgrade() {
                let _ = sync_ui(&window, &game.borrow());
            }
        }
    });

    window.on_cell_pressed({
        let game = Rc::clone(&game);
        let window = window.as_weak();
        move |x, y| {
            {
                let mut game = game.borrow_mut();
                if let (Ok(x), Ok(y)) = (u8::try_from(x), u8::try_from(y)) {
                    game.drag_origin = Some((x, y));
                }
                game.apply(x, y);
            }
            if let Some(window) = window.upgrade() {
                let _ = sync_ui(&window, &game.borrow());
            }
        }
    });

    window.on_cell_entered({
        let game = Rc::clone(&game);
        let window = window.as_weak();
        move |x, y| {
            game.borrow_mut().drag_to(x, y);
            if let Some(window) = window.upgrade() {
                let _ = sync_ui(&window, &game.borrow());
            }
        }
    });

    window.on_check_update({
        let window = window.as_weak();
        move || {
            if let Some(window) = window.upgrade() {
                window.set_update_text(SharedString::from("Проверяю GitHub…"));
            }
            let window = window.clone();
            std::thread::spawn(move || {
                let result = update::check_for_update();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(window) = window.upgrade() else {
                        return;
                    };
                    match result {
                        Ok(update::UpdateDecision::UpToDate { local }) => {
                            window.set_update_text(SharedString::from(format!(
                                "Уже последняя сборка ({local})"
                            )));
                        }
                        Ok(update::UpdateDecision::Available { local, remote }) => {
                            match update::open_apk(&remote.apk_url) {
                                Ok(()) => {
                                    window.set_update_text(SharedString::from(format!(
                                        "Сборка {local} → {}. Скачайте APK и подтвердите установку",
                                        remote.version_code
                                    )));
                                }
                                Err(_) => {
                                    window.set_update_text(SharedString::from(format!(
                                        "Есть сборка {}. Скачайте: {}",
                                        remote.version_code, remote.apk_url
                                    )));
                                }
                            }
                        }
                        Err(error) => {
                            window.set_update_text(SharedString::from(format!(
                                "Не удалось проверить: {error}"
                            )));
                        }
                    }
                });
            });
        }
    });

    window.run().context("run window")?;
    Ok(())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("slint android backend");
    run_app().expect("run nonograms ui");
}
