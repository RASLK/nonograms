//! Puzzle identity, geometry, packed solution, and clues derived from it.

use std::fmt;

use crate::clues::{cell_filled, check_size, col_clues, required_bytes, row_clues};
use crate::error::Error;

/// Opaque puzzle identifier. Display is the inner string as-is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PuzzleId(String);

impl From<&str> for PuzzleId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for PuzzleId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for PuzzleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Canonical crossword: size, clues computed from the solution bits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    id: PuzzleId,
    width: u8,
    height: u8,
    row_clues: Vec<Vec<u8>>,
    col_clues: Vec<Vec<u8>>,
    solution: Vec<u8>,
}

impl Puzzle {
    /// Build a puzzle from packed row-major bits (`1` = must be filled).
    ///
    /// # Errors
    ///
    /// Returns an error if size is outside `1..=50` or the bit buffer length
    /// does not match the grid.
    pub fn from_solution(
        id: impl Into<PuzzleId>,
        width: u8,
        height: u8,
        solution_bits: &[u8],
    ) -> Result<Self, Error> {
        check_size(width, height)?;
        if solution_bits.len() != required_bytes(width, height) {
            return Err(Error::InvalidGeometry);
        }
        let row_clues = row_clues(width, height, solution_bits);
        let col_clues = col_clues(width, height, solution_bits);
        Ok(Self {
            id: id.into(),
            width,
            height,
            row_clues,
            col_clues,
            solution: solution_bits.to_vec(),
        })
    }

    #[must_use]
    pub fn id(&self) -> &PuzzleId {
        &self.id
    }

    #[must_use]
    pub fn width(&self) -> u8 {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> u8 {
        self.height
    }

    #[must_use]
    pub fn row_clues(&self) -> &[Vec<u8>] {
        &self.row_clues
    }

    #[must_use]
    pub fn col_clues(&self) -> &[Vec<u8>] {
        &self.col_clues
    }

    #[must_use]
    pub fn solution_bits(&self) -> &[u8] {
        &self.solution
    }

    pub(crate) fn solution_bit(&self, x: u8, y: u8) -> bool {
        cell_filled(&self.solution, self.width, x, y)
    }

    /// Whether the canonical solution requires this cell to be filled.
    ///
    /// # Errors
    ///
    /// Returns an error when `(x, y)` is outside the grid.
    pub fn solution_filled(&self, x: u8, y: u8) -> Result<bool, Error> {
        if x >= self.width || y >= self.height {
            return Err(Error::OutOfBounds);
        }
        Ok(self.solution_bit(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clues::pack_bits;

    #[test]
    fn puzzle_id_from_str_displays_inner_value() {
        let id = PuzzleId::from("plus-5x5");
        assert_eq!(id.to_string(), "plus-5x5");
    }

    #[test]
    fn from_solution_short_bits_returns_invalid_geometry() {
        assert_eq!(
            Puzzle::from_solution("g", 5, 5, &[0]),
            Err(Error::InvalidGeometry)
        );
    }

    #[test]
    fn from_solution_empty_row_yields_empty_clue() -> Result<(), Error> {
        let bits = pack_bits(3, 1, |_, _| false);
        let puzzle = Puzzle::from_solution("empty-row", 3, 1, &bits)?;
        assert_eq!(puzzle.row_clues(), &[Vec::<u8>::new()][..]);
        assert_eq!(puzzle.col_clues(), &[vec![], vec![], vec![]][..]);
        Ok(())
    }
}
