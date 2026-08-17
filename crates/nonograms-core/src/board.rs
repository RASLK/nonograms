//! Player grid: empty construction, cell strokes, and axis-aligned paint.

use crate::cell::{Cell, Stroke};
use crate::clues::check_size;
use crate::error::Error;
use crate::puzzle::Puzzle;

/// Mutable player board, cells in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    width: u8,
    height: u8,
    cells: Vec<Cell>,
}

impl Board {
    /// Empty board: every cell starts as [`Cell::Empty`].
    ///
    /// # Errors
    ///
    /// Returns an error if size is outside `1..=50`.
    pub fn new_empty(width: u8, height: u8) -> Result<Self, Error> {
        check_size(width, height)?;
        let len = usize::from(width) * usize::from(height);
        Ok(Self {
            width,
            height,
            cells: vec![Cell::Empty; len],
        })
    }

    #[must_use]
    pub fn width(&self) -> u8 {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> u8 {
        self.height
    }

    fn cell_index(&self, x: u8, y: u8) -> Result<usize, Error> {
        if x >= self.width || y >= self.height {
            return Err(Error::OutOfBounds);
        }
        Ok(usize::from(y) * usize::from(self.width) + usize::from(x))
    }

    /// Cell at `(x, y)`. Origin is top-left.
    ///
    /// # Errors
    ///
    /// Returns an error when the coordinate is outside the board.
    pub fn cell(&self, x: u8, y: u8) -> Result<Cell, Error> {
        let index = self.cell_index(x, y)?;
        self.cells.get(index).copied().ok_or(Error::OutOfBounds)
    }

    /// Apply a stroke to one cell.
    ///
    /// # Errors
    ///
    /// Returns an error when the coordinate is outside the board.
    pub fn set_cell(&mut self, x: u8, y: u8, stroke: Stroke) -> Result<(), Error> {
        let index = self.cell_index(x, y)?;
        let Some(cell) = self.cells.get_mut(index) else {
            return Err(Error::OutOfBounds);
        };
        *cell = Cell::from(stroke);
        Ok(())
    }

    /// Inclusive axis-aligned segment. Diagonal endpoints are rejected.
    ///
    /// # Errors
    ///
    /// Returns an error for a diagonal, or if either endpoint is out of bounds.
    pub fn paint_line(
        &mut self,
        x0: u8,
        y0: u8,
        x1: u8,
        y1: u8,
        stroke: Stroke,
    ) -> Result<(), Error> {
        if x0 != x1 && y0 != y1 {
            return Err(Error::DiagonalLine);
        }
        self.cell_index(x0, y0)?;
        self.cell_index(x1, y1)?;
        if y0 == y1 {
            let (x_start, x_end) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
            for x in x_start..=x_end {
                self.set_cell(x, y0, stroke)?;
            }
        } else {
            let (y_start, y_end) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
            for y in y_start..=y_end {
                self.set_cell(x0, y, stroke)?;
            }
        }
        Ok(())
    }

    /// Cells of row `y`, left to right.
    ///
    /// # Errors
    ///
    /// Returns an error when `y` is outside the board.
    pub fn row(&self, y: u8) -> Result<Vec<Cell>, Error> {
        (0..self.width).map(|x| self.cell(x, y)).collect()
    }

    /// Cells of column `x`, top to bottom.
    ///
    /// # Errors
    ///
    /// Returns an error when `x` is outside the board.
    pub fn column(&self, x: u8) -> Result<Vec<Cell>, Error> {
        (0..self.height).map(|y| self.cell(x, y)).collect()
    }

    /// Fill every cell whose solution bit is 1. Other cells are left as-is.
    ///
    /// # Errors
    ///
    /// Returns an error if the board size does not match the puzzle.
    pub fn apply_solution(&mut self, puzzle: &Puzzle) -> Result<(), Error> {
        if self.width != puzzle.width() || self.height != puzzle.height() {
            return Err(Error::SizeMismatch);
        }
        for y in 0..self.height {
            for x in 0..self.width {
                if puzzle.solution_filled(x, y)? {
                    self.set_cell(x, y, Stroke::Fill)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_cell_fill_mark_clear_updates_state() -> Result<(), Error> {
        let mut board = Board::new_empty(3, 2)?;
        board.set_cell(1, 1, Stroke::Fill)?;
        assert_eq!(board.cell(1, 1)?, Cell::Filled);
        board.set_cell(1, 1, Stroke::Mark)?;
        assert_eq!(board.cell(1, 1)?, Cell::Marked);
        board.set_cell(1, 1, Stroke::Clear)?;
        assert_eq!(board.cell(1, 1)?, Cell::Empty);
        Ok(())
    }

    #[test]
    fn paint_line_horizontal_fills_inclusive_span() -> Result<(), Error> {
        let mut board = Board::new_empty(5, 3)?;
        board.paint_line(1, 2, 4, 2, Stroke::Fill)?;
        assert_eq!(board.cell(0, 2)?, Cell::Empty);
        assert_eq!(board.cell(1, 2)?, Cell::Filled);
        assert_eq!(board.cell(4, 2)?, Cell::Filled);
        assert_eq!(board.cell(1, 1)?, Cell::Empty);
        Ok(())
    }

    #[test]
    fn paint_line_vertical_fills_inclusive_span() -> Result<(), Error> {
        let mut board = Board::new_empty(4, 5)?;
        board.paint_line(2, 4, 2, 0, Stroke::Mark)?;
        assert_eq!(board.cell(2, 0)?, Cell::Marked);
        assert_eq!(board.cell(2, 4)?, Cell::Marked);
        assert_eq!(board.cell(1, 2)?, Cell::Empty);
        Ok(())
    }

    #[test]
    fn paint_line_diagonal_returns_error() -> Result<(), Error> {
        let mut board = Board::new_empty(5, 5)?;
        assert_eq!(
            board.paint_line(0, 0, 1, 1, Stroke::Fill),
            Err(Error::DiagonalLine)
        );
        Ok(())
    }

    #[test]
    fn paint_line_out_of_bounds_returns_error() -> Result<(), Error> {
        let mut board = Board::new_empty(2, 2)?;
        assert_eq!(
            board.paint_line(0, 0, 2, 0, Stroke::Fill),
            Err(Error::OutOfBounds)
        );
        Ok(())
    }

    #[test]
    fn set_cell_out_of_bounds_returns_error() -> Result<(), Error> {
        let mut board = Board::new_empty(1, 1)?;
        assert_eq!(board.set_cell(1, 0, Stroke::Fill), Err(Error::OutOfBounds));
        Ok(())
    }
}
