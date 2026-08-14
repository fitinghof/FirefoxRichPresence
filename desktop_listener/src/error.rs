use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Invalid site presence configuration")]
    InvalidConfig,
    #[error("Something went wrong when taling to discord API")]
    DiscordApiFailure,
}

pub type Result<T> = std::result::Result<T, Error>;
