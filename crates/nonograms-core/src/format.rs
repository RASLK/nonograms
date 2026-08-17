//! Text format `.nonogram`: comments, `{width}x{height}`, then the solution grid.

use crate::clues::pack_bits;
use crate::error::Error;
use crate::puzzle::{Puzzle, PuzzleId};

fn is_comment(line: &str) -> bool {
    line.starts_with('#') && line.bytes().any(|b| b != b'#' && b != b'.')
}

fn is_grid_line(line: &str) -> bool {
    !line.is_empty() && line.bytes().all(|b| b == b'.' || b == b'#')
}

fn parse_size_header(line: &str) -> Result<(u8, u8), Error> {
    let Some((width_raw, height_raw)) = line.split_once('x') else {
        return Err(Error::InvalidSizeHeader);
    };
    let width: u8 = width_raw.parse().map_err(|_| Error::InvalidSizeHeader)?;
    let height: u8 = height_raw.parse().map_err(|_| Error::InvalidSizeHeader)?;
    Ok((width, height))
}

/// Parse a `.nonogram` document. `id` is not stored in the file.
///
/// # Errors
///
/// Returns an error for missing geometry, bad alphabet, ragged rows, or size mismatch.
pub fn parse(text: &str, id: impl Into<PuzzleId>) -> Result<Puzzle, Error> {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let (width, height) = loop {
        match lines.next() {
            None => return Err(Error::EmptyInput),
            Some(line) if is_comment(line) => {}
            Some(line) => break parse_size_header(line)?,
        }
    };

    let mut rows = Vec::with_capacity(usize::from(height));
    while rows.len() < usize::from(height) {
        let line = match lines.next() {
            None => return Err(Error::SizeMismatch),
            Some(line) => line,
        };
        if is_comment(line) {
            return Err(Error::CommentBetweenRows);
        }
        if !is_grid_line(line) {
            return Err(Error::InvalidAlphabet);
        }
        if line.len() != usize::from(width) {
            return Err(Error::RaggedRows);
        }
        rows.push(line.to_owned());
    }

    for line in lines {
        if is_comment(line) {
            continue;
        }
        if is_grid_line(line) {
            return Err(Error::SizeMismatch);
        }
        return Err(Error::TrailingContent);
    }

    let bits = pack_bits(width, height, |x, y| {
        rows.get(usize::from(y))
            .and_then(|row| row.as_bytes().get(usize::from(x)))
            .is_some_and(|b| *b == b'#')
    });
    Puzzle::from_solution(id, width, height, &bits)
}

fn format_one_clue(clue: &[u8]) -> String {
    if clue.is_empty() {
        return "[]".to_owned();
    }
    let inner = clue
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{inner}]")
}

fn format_clue_groups(groups: &[Vec<u8>]) -> String {
    groups
        .iter()
        .map(|clue| format_one_clue(clue))
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_solution(puzzle: &Puzzle) -> String {
    let mut lines = Vec::with_capacity(usize::from(puzzle.height()));
    for y in 0..puzzle.height() {
        let mut row = String::with_capacity(usize::from(puzzle.width()));
        for x in 0..puzzle.width() {
            let filled = puzzle.solution_bit(x, y);
            row.push(if filled { '#' } else { '.' });
        }
        lines.push(row);
    }
    lines.join("\n")
}

/// Human-readable dump for CLI `show`.
#[must_use]
pub fn display_puzzle(puzzle: &Puzzle) -> String {
    format!(
        "{} {}x{}\nrows: {}\ncols: {}\n{}",
        puzzle.id(),
        puzzle.width(),
        puzzle.height(),
        format_clue_groups(puzzle.row_clues()),
        format_clue_groups(puzzle.col_clues()),
        render_solution(puzzle)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLUS: &str = include_str!("../../../puzzles/plus-5x5.nonogram");
    const EMPTY: &str = include_str!("../../../puzzles/empty-1x1.nonogram");
    const FULL: &str = include_str!("../../../puzzles/full-3x3.nonogram");

    #[test]
    fn parse_plus_5x5_yields_expected_size_and_grid() -> Result<(), Error> {
        let puzzle = parse(PLUS, "plus-5x5")?;
        assert_eq!(puzzle.width(), 5);
        assert_eq!(puzzle.height(), 5);
        assert_eq!(puzzle.id().to_string(), "plus-5x5");
        assert!(!puzzle.solution_filled(0, 0)?);
        assert!(puzzle.solution_filled(2, 0)?);
        assert!(puzzle.solution_filled(0, 2)?);
        assert!(puzzle.solution_filled(4, 2)?);
        assert_eq!(
            render_solution(&puzzle),
            "..#..\n..#..\n#####\n..#..\n..#.."
        );
        Ok(())
    }

    #[test]
    fn parse_ragged_rows_returns_error() {
        let text = "5x5\n..#..\n..#..\n####\n..#..\n..#..\n";
        assert_eq!(parse(text, "ragged"), Err(Error::RaggedRows));
    }

    #[test]
    fn parse_bad_alphabet_returns_error() {
        let text = "5x5\n..#..\n..X..\n#####\n..#..\n..#..\n";
        assert_eq!(parse(text, "bad"), Err(Error::InvalidAlphabet));
    }

    #[test]
    fn parse_size_mismatch_returns_error() {
        let too_few = "5x5\n..#..\n..#..\n#####\n..#..\n";
        assert_eq!(parse(too_few, "short"), Err(Error::SizeMismatch));
        let too_many = "5x5\n..#..\n..#..\n#####\n..#..\n..#..\n#####\n";
        assert_eq!(parse(too_many, "long"), Err(Error::SizeMismatch));
    }

    #[test]
    fn parse_empty_and_full_fixtures() -> Result<(), Error> {
        let empty = parse(EMPTY, "empty-1x1")?;
        assert_eq!(empty.width(), 1);
        assert_eq!(empty.height(), 1);
        assert!(!empty.solution_filled(0, 0)?);
        let full = parse(FULL, "full-3x3")?;
        assert_eq!(full.width(), 3);
        assert!(full.solution_filled(1, 1)?);
        Ok(())
    }

    #[test]
    fn parse_rejects_uppercase_x_in_size_header() {
        assert_eq!(parse("5X5\n.\n", "x"), Err(Error::InvalidSizeHeader));
    }

    #[test]
    fn parse_comment_between_grid_rows_returns_error() {
        let text = "2x2\n..\n# comment\n..\n";
        assert_eq!(parse(text, "c"), Err(Error::CommentBetweenRows));
    }
}
