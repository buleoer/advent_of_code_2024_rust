
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error")]
    IOError(#[from] std::io::Error),

    #[error("Parsing error")]
    ParsingError(#[from] nom::error::Error<String>),

    #[error("Invalid input")]
    InvalidInput,
}

