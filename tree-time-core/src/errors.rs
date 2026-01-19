use std::error::Error as StdError;

#[derive(Debug)]
pub enum GlobSource {
    Paths,
    Exclude,
    Include,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("invalid parameters: {message}")]
    InvalidParams { message: String },

    #[error("no paths were checked")]
    NoneChecked,

    #[error("invalid glob pattern in {which:?} - {pattern}: {message}")]
    InvalidGlob {
        which: GlobSource,
        pattern: String,
        message: String,
        #[source]
        source: Option<Box<dyn StdError + Send + Sync>>,
    },

    #[error("failed to compile include/exclude filters — {message}")]
    CompileFilters {
        message: String,
        #[source]
        source: Option<Box<dyn StdError + Send + Sync>>,
    },

    #[error("timeout")]
    Timeout,
}
