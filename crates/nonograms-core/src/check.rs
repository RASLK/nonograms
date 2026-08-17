//! Line feasibility and whole-board solve status.

use std::fmt;

use crate::board::Board;
use crate::cell::Cell;
use crate::error::Error;
use crate::puzzle::Puzzle;

/// Status of one row or column against its clues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineStatus {
    Incomplete,
    Satisfied,
    Contradiction,
}

/// Status of the whole board against the puzzle solution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SolveStatus {
    InProgress,
    Solved,
    HasMistakes,
}

impl fmt::Display for SolveStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InProgress => f.write_str("InProgress"),
            Self::Solved => f.write_str("Solved"),
            Self::HasMistakes => f.write_str("HasMistakes"),
        }
    }
}

fn filled_runs(cells: &[Cell]) -> Vec<u8> {
    let mut runs = Vec::new();
    let mut current = 0_u8;
    for cell in cells {
        if *cell == Cell::Filled {
            current = current.saturating_add(1);
        } else if current > 0 {
            runs.push(current);
            current = 0;
        }
    }
    if current > 0 {
        runs.push(current);
    }
    runs
}

fn can_place_run(cells: &[Cell], start: usize, len: usize) -> bool {
    if len == 0 {
        return false;
    }
    let Some(slice) = cells.get(start..start.saturating_add(len)) else {
        return false;
    };
    if slice.len() != len {
        return false;
    }
    if slice.contains(&Cell::Marked) {
        return false;
    }
    match cells.get(start.saturating_add(len)) {
        Some(Cell::Filled) => false,
        Some(Cell::Empty | Cell::Marked) | None => true,
    }
}

fn line_feasible(clues: &[u8], cells: &[Cell]) -> bool {
    let n = cells.len();
    let m = clues.len();
    let stride = m + 1;
    let mut memo = vec![None; (n + 1) * stride];
    feasible_from(clues, cells, 0, 0, &mut memo, stride)
}

fn feasible_from(
    clues: &[u8],
    cells: &[Cell],
    pos: usize,
    clue_idx: usize,
    memo: &mut [Option<bool>],
    stride: usize,
) -> bool {
    let Some(key) = pos
        .checked_mul(stride)
        .and_then(|p| p.checked_add(clue_idx))
    else {
        return false;
    };
    if let Some(&Some(cached)) = memo.get(key) {
        return cached;
    }
    let result = if clue_idx == clues.len() {
        cells
            .get(pos..)
            .is_none_or(|rest| rest.iter().all(|cell| *cell != Cell::Filled))
    } else if pos >= cells.len() {
        false
    } else {
        let mut ok = false;
        if cells.get(pos).is_some_and(|cell| *cell != Cell::Filled) {
            ok |= feasible_from(clues, cells, pos + 1, clue_idx, memo, stride);
        }
        if let Some(&run) = clues.get(clue_idx) {
            let run = usize::from(run);
            if can_place_run(cells, pos, run) {
                let end = pos + run;
                if clue_idx + 1 == clues.len() {
                    ok |= feasible_from(clues, cells, end, clue_idx + 1, memo, stride);
                } else if cells.get(end).is_some_and(|cell| *cell != Cell::Filled) {
                    ok |= feasible_from(clues, cells, end + 1, clue_idx + 1, memo, stride);
                }
            }
        }
        ok
    };
    if let Some(slot) = memo.get_mut(key) {
        *slot = Some(result);
    }
    result
}

/// Compare current `Filled` runs with clues; detect already-impossible lines.
#[must_use]
pub fn line_status(clues: &[u8], cells: &[Cell]) -> LineStatus {
    if !line_feasible(clues, cells) {
        return LineStatus::Contradiction;
    }
    if filled_runs(cells).as_slice() == clues {
        LineStatus::Satisfied
    } else {
        LineStatus::Incomplete
    }
}

fn same_size(puzzle: &Puzzle, board: &Board) -> Result<(), Error> {
    if puzzle.width() == board.width() && puzzle.height() == board.height() {
        Ok(())
    } else {
        Err(Error::SizeMismatch)
    }
}

/// Status of row `y` on `board` against `puzzle` row clues.
///
/// # Errors
///
/// Returns an error if sizes differ or `y` is out of bounds.
pub fn row_status(puzzle: &Puzzle, board: &Board, y: u8) -> Result<LineStatus, Error> {
    same_size(puzzle, board)?;
    let clues = puzzle
        .row_clues()
        .get(usize::from(y))
        .ok_or(Error::OutOfBounds)?;
    let cells = board.row(y)?;
    Ok(line_status(clues, &cells))
}

/// Status of column `x` on `board` against `puzzle` column clues.
///
/// # Errors
///
/// Returns an error if sizes differ or `x` is out of bounds.
pub fn col_status(puzzle: &Puzzle, board: &Board, x: u8) -> Result<LineStatus, Error> {
    same_size(puzzle, board)?;
    let clues = puzzle
        .col_clues()
        .get(usize::from(x))
        .ok_or(Error::OutOfBounds)?;
    let cells = board.column(x)?;
    Ok(line_status(clues, &cells))
}

/// Whole-board status versus the packed solution.
///
/// # Errors
///
/// Returns an error if puzzle and board sizes differ.
pub fn solve_status(puzzle: &Puzzle, board: &Board) -> Result<SolveStatus, Error> {
    same_size(puzzle, board)?;
    let mut missing_fill = false;
    let mut extra_fill = false;
    for y in 0..puzzle.height() {
        for x in 0..puzzle.width() {
            let should_fill = puzzle.solution_filled(x, y)?;
            let cell = board.cell(x, y)?;
            match (should_fill, cell) {
                (true, Cell::Filled) => {}
                (true, Cell::Empty | Cell::Marked) => missing_fill = true,
                (false, Cell::Filled) => extra_fill = true,
                (false, Cell::Empty | Cell::Marked) => {}
            }
        }
    }
    if extra_fill {
        Ok(SolveStatus::HasMistakes)
    } else if missing_fill {
        Ok(SolveStatus::InProgress)
    } else {
        Ok(SolveStatus::Solved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Stroke;
    use crate::format::parse;

    const PLUS: &str = include_str!("../../../puzzles/plus-5x5.nonogram");
    const EMPTY: &str = include_str!("../../../puzzles/empty-1x1.nonogram");
    const FULL: &str = include_str!("../../../puzzles/full-3x3.nonogram");

    #[test]
    fn empty_board_solve_status_is_in_progress() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        let board = Board::new_empty(puzzle.width(), puzzle.height())?;
        assert_eq!(solve_status(&puzzle, &board)?, SolveStatus::InProgress);
        Ok(())
    }

    #[test]
    fn full_correct_fill_solve_status_is_solved() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        let mut board = Board::new_empty(puzzle.width(), puzzle.height())?;
        board.apply_solution(&puzzle)?;
        assert_eq!(solve_status(&puzzle, &board)?, SolveStatus::Solved);
        Ok(())
    }

    #[test]
    fn extra_fill_on_empty_solution_cell_is_has_mistakes() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        let mut board = Board::new_empty(puzzle.width(), puzzle.height())?;
        board.apply_solution(&puzzle)?;
        board.set_cell(0, 0, Stroke::Fill)?;
        assert_eq!(solve_status(&puzzle, &board)?, SolveStatus::HasMistakes);
        Ok(())
    }

    #[test]
    fn row_overfill_line_status_is_contradiction() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        let mut board = Board::new_empty(puzzle.width(), puzzle.height())?;
        board.paint_line(0, 0, 4, 0, Stroke::Fill)?;
        assert_eq!(row_status(&puzzle, &board, 0)?, LineStatus::Contradiction);
        Ok(())
    }

    #[test]
    fn empty_1x1_has_empty_clues_and_is_solved_when_unfilled() -> Result<(), Error> {
        let puzzle = parse(EMPTY, "empty-1x1")?;
        assert!(puzzle.row_clues()[0].is_empty());
        assert!(puzzle.col_clues()[0].is_empty());
        let board = Board::new_empty(1, 1)?;
        assert_eq!(solve_status(&puzzle, &board)?, SolveStatus::Solved);
        let mut marked = Board::new_empty(1, 1)?;
        marked.set_cell(0, 0, Stroke::Mark)?;
        assert_eq!(solve_status(&puzzle, &marked)?, SolveStatus::Solved);
        Ok(())
    }

    #[test]
    fn marked_on_empty_solution_cells_keeps_solved() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        let mut board = Board::new_empty(puzzle.width(), puzzle.height())?;
        board.apply_solution(&puzzle)?;
        board.set_cell(0, 0, Stroke::Mark)?;
        board.set_cell(1, 0, Stroke::Mark)?;
        assert_eq!(solve_status(&puzzle, &board)?, SolveStatus::Solved);
        Ok(())
    }

    #[test]
    fn full_3x3_empty_board_is_in_progress() -> Result<(), Error> {
        let puzzle = parse(FULL, "full-3x3")?;
        let board = Board::new_empty(3, 3)?;
        assert_eq!(solve_status(&puzzle, &board)?, SolveStatus::InProgress);
        Ok(())
    }

    #[test]
    fn incomplete_line_is_not_satisfied() {
        let clues = [3_u8];
        let cells = [
            Cell::Filled,
            Cell::Filled,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
        ];
        assert_eq!(line_status(&clues, &cells), LineStatus::Incomplete);
    }

    #[test]
    fn satisfied_line_matches_filled_runs() {
        let clues = [1_u8, 1];
        let cells = [
            Cell::Filled,
            Cell::Marked,
            Cell::Filled,
            Cell::Empty,
            Cell::Empty,
        ];
        assert_eq!(line_status(&clues, &cells), LineStatus::Satisfied);
    }
}
