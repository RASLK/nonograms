use std::env;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use nonograms_core::{Board, Puzzle, PuzzleId, SolveStatus, display_puzzle, parse, solve_status};

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args.next().context("missing command")?;
    let path = args.next().context("missing path")?;
    match command.as_str() {
        "show" => cmd_show(&path),
        "check" => cmd_check(&path),
        "demo" => cmd_demo(&path),
        other => bail!("unknown command: {other}"),
    }
}

fn puzzle_id_from_path(path: &str) -> PuzzleId {
    match Path::new(path).file_stem().and_then(|s| s.to_str()) {
        Some(stem) => PuzzleId::from(stem),
        None => PuzzleId::from(path),
    }
}

fn load_puzzle(path: &str) -> Result<Puzzle> {
    let text = fs::read_to_string(path).with_context(|| format!("failed to read {path}"))?;
    let id = puzzle_id_from_path(path);
    parse(&text, id).with_context(|| format!("failed to parse {path}"))
}

fn cmd_show(path: &str) -> Result<()> {
    let puzzle = load_puzzle(path)?;
    println!("{}", display_puzzle(&puzzle));
    Ok(())
}

fn cmd_check(path: &str) -> Result<()> {
    let puzzle = load_puzzle(path)?;
    let empty = Board::new_empty(puzzle.width(), puzzle.height())?;
    println!("empty: {}", solve_status(&puzzle, &empty)?);
    let mut filled = Board::new_empty(puzzle.width(), puzzle.height())?;
    filled.apply_solution(&puzzle)?;
    println!("solution: {}", solve_status(&puzzle, &filled)?);
    Ok(())
}

fn cmd_demo(path: &str) -> Result<()> {
    let puzzle = load_puzzle(path)?;
    let mut board = Board::new_empty(puzzle.width(), puzzle.height())?;
    board.apply_solution(&puzzle)?;
    match solve_status(&puzzle, &board)? {
        SolveStatus::Solved => {
            println!("solved");
            Ok(())
        }
        other => bail!("demo expected solved, got {other}"),
    }
}
