use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodegenError {
    #[error("Blueprint validation failed: {0}")]
    InvalidBlueprint(String),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Unsupported target format {format:?} for media type {media:?}")]
    UnsupportedTarget {
        format: aniyomi_blueprint::TargetFormat,
        media: aniyomi_blueprint::MediaType,
    },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
