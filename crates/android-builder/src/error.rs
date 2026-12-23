use thiserror::Error;

#[derive(Debug, Error)]
pub enum BuilderError {
    #[error("Codegen error: {0}")]
    Codegen(#[from] aniyomi_codegen::CodegenError),

    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Missing required tool '{tool}': {hint}")]
    MissingTool { tool: String, hint: String },

    #[error("Command '{cmd}' failed (exit {code:?}):\n{output}")]
    CommandFailed {
        cmd: String,
        code: Option<i32>,
        output: String,
    },

    #[error("Build output not found: {0}")]
    OutputNotFound(String),
}
