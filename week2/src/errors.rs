use thiserror::Error;

#[derive(Error, Debug)]
pub enum RegError {
    #[error("I/O or Registry error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unknown registry hive: '{0}'")]
    UnknownHive(String),

    #[error("Invalid menu option: '{0}'")]
    InvalidOption(String),

    #[error("Subkey path cannot be empty!")]
    EmptySubkey,

    #[error("Invalid input option: '{0}'")]
    InvalidInput(String),
}

// Optional: shorthand alias so you can write `Result<()>` instead of `Result<(), AppError>`
pub type Result<T> = std::result::Result<T, RegError>;