//! Error types for the quality compliance system.

use std::path::PathBuf;
use thiserror::Error;

/// Result type alias for QC operations.
pub type QcResult<T> = Result<T, QcError>;

/// Top-level error type for the quality compliance system.
#[derive(Debug, Error)]
pub enum QcError {
    /// Configuration file not found.
    #[error("configuration file not found: {path}")]
    ConfigNotFound { path: PathBuf },

    /// Configuration parse error.
    #[error("failed to parse configuration: {message}")]
    ConfigParse { message: String },

    /// Configuration validation error.
    #[error("invalid configuration: {message}")]
    ConfigInvalid { message: String },

    /// Analyzer execution failed.
    #[error("analyzer '{analyzer}' failed: {message}")]
    AnalyzerFailed { analyzer: String, message: String },

    /// Analyzer not found.
    #[error("analyzer not found: {name}")]
    AnalyzerNotFound { name: String },

    /// External tool not found.
    #[error("external tool not found: {tool} (required for {analyzer})")]
    ToolNotFound { tool: String, analyzer: String },

    /// IO error.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// TOML parse error.
    #[error("TOML parse error: {0}")]
    Toml(#[from] toml::de::Error),

    /// Generic internal error.
    #[error("internal error: {0}")]
    Internal(String),
}

impl QcError {
    /// Create a config parse error.
    pub fn config_parse(message: impl Into<String>) -> Self {
        Self::ConfigParse {
            message: message.into(),
        }
    }

    /// Create a config validation error.
    pub fn config_invalid(message: impl Into<String>) -> Self {
        Self::ConfigInvalid {
            message: message.into(),
        }
    }

    /// Create an analyzer failed error.
    pub fn analyzer_failed(analyzer: impl Into<String>, message: impl Into<String>) -> Self {
        Self::AnalyzerFailed {
            analyzer: analyzer.into(),
            message: message.into(),
        }
    }

    /// Create a tool not found error.
    pub fn tool_not_found(tool: impl Into<String>, analyzer: impl Into<String>) -> Self {
        Self::ToolNotFound {
            tool: tool.into(),
            analyzer: analyzer.into(),
        }
    }
}
