use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid color '{0}', expected #RRGGBB or #RRGGBBAA")]
    InvalidColor(String),
    #[error("palette is missing color '{0}'")]
    MissingColor(String),
    #[error("invalid palette: {0}")]
    InvalidPalette(String),
    #[error("contrast of '{foreground}' on '{background}' is {ratio:.2}, below WCAG AA 4.5")]
    InsufficientContrast {
        foreground: String,
        background: String,
        ratio: f64,
    },
    #[error("cannot parse TOML: {0}")]
    TomlParse(#[from] toml::de::Error),
    #[error("cannot serialize TOML: {0}")]
    TomlSerialize(#[from] toml::ser::Error),
    #[error("template '{name}' failed: {source}")]
    Template {
        name: String,
        #[source]
        source: minijinja::Error,
    },
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("path {0} is outside the home directory")]
    OutsideHome(PathBuf),
    #[error("no backup found in {0}")]
    NoBackup(PathBuf),
    #[error("config writer failed for {path}: {message}")]
    ConfigWrite { path: PathBuf, message: String },
}

pub fn io_error(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> CoreError {
    let path = path.into();
    move |source| CoreError::Io { path, source }
}
