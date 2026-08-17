//! Domain and format errors. Messages stay lowercase and have no trailing period.

use thiserror::Error;

/// Recoverable failure from constructors, board edits, or `.nonogram` parsing.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Error {
    #[error("size must be between 1 and 50")]
    SizeOutOfRange,
    #[error("invalid puzzle geometry")]
    InvalidGeometry,
    #[error("coordinates out of bounds")]
    OutOfBounds,
    #[error("diagonal line is not allowed")]
    DiagonalLine,
    #[error("ragged rows")]
    RaggedRows,
    #[error("invalid alphabet")]
    InvalidAlphabet,
    #[error("size mismatch")]
    SizeMismatch,
    #[error("invalid size header")]
    InvalidSizeHeader,
    #[error("empty input")]
    EmptyInput,
    #[error("comment between grid rows")]
    CommentBetweenRows,
    #[error("trailing content after grid")]
    TrailingContent,
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn error_messages_are_lowercase_without_trailing_period() {
        let errors = [
            Error::SizeOutOfRange,
            Error::InvalidGeometry,
            Error::OutOfBounds,
            Error::DiagonalLine,
            Error::RaggedRows,
            Error::InvalidAlphabet,
            Error::SizeMismatch,
            Error::InvalidSizeHeader,
            Error::EmptyInput,
            Error::CommentBetweenRows,
            Error::TrailingContent,
        ];
        for error in errors {
            let message = error.to_string();
            assert!(!message.is_empty());
            assert_eq!(message, message.to_lowercase());
            assert!(!message.ends_with('.'));
        }
    }
}
