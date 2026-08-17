//! Cell state on a player board and the stroke that produces it.

/// State of one board cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Cell {
    #[default]
    Empty,
    Filled,
    Marked,
}

/// Player action applied to a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stroke {
    Fill,
    Mark,
    Clear,
}

impl From<Stroke> for Cell {
    fn from(stroke: Stroke) -> Self {
        match stroke {
            Stroke::Fill => Self::Filled,
            Stroke::Mark => Self::Marked,
            Stroke::Clear => Self::Empty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stroke_fill_maps_to_filled_cell() {
        assert_eq!(Cell::from(Stroke::Fill), Cell::Filled);
        assert_eq!(Cell::from(Stroke::Mark), Cell::Marked);
        assert_eq!(Cell::from(Stroke::Clear), Cell::Empty);
    }
}
