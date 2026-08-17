//! Packed solution bits and clue runs derived from them.

use crate::error::Error;

pub(crate) fn required_bytes(width: u8, height: u8) -> usize {
    let cells = usize::from(width) * usize::from(height);
    cells.div_ceil(8)
}

pub(crate) fn cell_filled(bits: &[u8], width: u8, x: u8, y: u8) -> bool {
    let index = usize::from(y) * usize::from(width) + usize::from(x);
    let Some(byte) = bits.get(index / 8) else {
        return false;
    };
    byte & (1 << (index % 8)) != 0
}

pub(crate) fn pack_bits(width: u8, height: u8, is_filled: impl Fn(u8, u8) -> bool) -> Vec<u8> {
    let mut bits = vec![0_u8; required_bytes(width, height)];
    for y in 0..height {
        for x in 0..width {
            if is_filled(x, y) {
                let index = usize::from(y) * usize::from(width) + usize::from(x);
                if let Some(byte) = bits.get_mut(index / 8) {
                    *byte |= 1 << (index % 8);
                }
            }
        }
    }
    bits
}

fn runs_in_line(filled: impl Iterator<Item = bool>) -> Vec<u8> {
    let mut clues = Vec::new();
    let mut run = 0_u8;
    for is_filled in filled {
        if is_filled {
            run = run.saturating_add(1);
        } else if run > 0 {
            clues.push(run);
            run = 0;
        }
    }
    if run > 0 {
        clues.push(run);
    }
    clues
}

pub(crate) fn row_clues(width: u8, height: u8, bits: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::with_capacity(usize::from(height));
    for y in 0..height {
        out.push(runs_in_line(
            (0..width).map(|x| cell_filled(bits, width, x, y)),
        ));
    }
    out
}

pub(crate) fn col_clues(width: u8, height: u8, bits: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::with_capacity(usize::from(width));
    for x in 0..width {
        out.push(runs_in_line(
            (0..height).map(|y| cell_filled(bits, width, x, y)),
        ));
    }
    out
}

/// Shared size bound for puzzle and board constructors.
pub(crate) fn check_size(width: u8, height: u8) -> Result<(), Error> {
    if (1..=50).contains(&width) && (1..=50).contains(&height) {
        Ok(())
    } else {
        Err(Error::SizeOutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::parse;
    use crate::puzzle::Puzzle;

    const PLUS: &str = include_str!("../../../puzzles/plus-5x5.nonogram");
    const EMPTY: &str = include_str!("../../../puzzles/empty-1x1.nonogram");

    #[test]
    fn clues_from_plus_solution_match_cross_runs() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        let expected_rows: &[Vec<u8>] = &[vec![1], vec![1], vec![5], vec![1], vec![1]];
        let expected_cols: &[Vec<u8>] = &[vec![1], vec![1], vec![5], vec![1], vec![1]];
        assert_eq!(puzzle.row_clues(), expected_rows);
        assert_eq!(puzzle.col_clues(), expected_cols);
        Ok(())
    }

    #[test]
    fn clues_from_empty_solution_are_empty_vecs() -> Result<(), Error> {
        let puzzle = parse(EMPTY, "empty-1x1")?;
        assert_eq!(puzzle.row_clues(), &[Vec::<u8>::new()][..]);
        assert_eq!(puzzle.col_clues(), &[Vec::<u8>::new()][..]);
        assert_ne!(puzzle.row_clues()[0], vec![0]);
        Ok(())
    }

    #[test]
    fn from_solution_rejects_size_outside_range() {
        let bits = pack_bits(1, 1, |_, _| false);
        assert_eq!(
            Puzzle::from_solution("z", 0, 1, &bits),
            Err(Error::SizeOutOfRange)
        );
        let wide = pack_bits(51, 1, |_, _| false);
        assert_eq!(
            Puzzle::from_solution("z", 51, 1, &wide),
            Err(Error::SizeOutOfRange)
        );
    }
}
