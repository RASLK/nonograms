//! Domain types and rules for Nonograms puzzles.

mod board;
mod cell;
mod check;
mod clues;
mod error;
mod format;
mod puzzle;

pub use board::Board;
pub use cell::{Cell, Stroke};
pub use check::{LineStatus, SolveStatus, col_status, line_status, row_status, solve_status};
pub use error::Error;
pub use format::{display_puzzle, parse};
pub use puzzle::{Puzzle, PuzzleId};
