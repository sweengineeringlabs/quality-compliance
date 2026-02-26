//! Public traits for extensible components.

use async_trait::async_trait;
use std::path::Path;

use crate::spi::{AnalysisResult, ComplianceReport, Dimension, OutputFormat, QcResult};
use crate::core::config::Config;

/// Trait for quality analyzers.
///
/// Analyzers check code against specific rules and produce findings.
/// Each analyzer is responsible for a single dimension or tool.
#[async_trait]
pub trait Analyzer: Send + Sync {
    /// Unique identifier for this analyzer.
    fn id(&self) -> &str;

    /// Human-readable name.
    fn name(&self) -> &str;

    /// Quality dimension this analyzer covers.
    fn dimension(&self) -> Dimension;

    /// Check if this analyzer is available (e.g., required tools installed).
    async fn is_available(&self) -> bool;

    /// Run analysis on the given project path.
    async fn analyze(&self, project_path: &Path, config: &Config) -> QcResult<AnalysisResult>;
}

/// Trait for report formatters.
///
/// Reporters convert compliance reports to different output formats.
pub trait Reporter: Send + Sync {
    /// Output format this reporter produces.
    fn format(&self) -> OutputFormat;

    /// Render the report to a string.
    fn render(&self, report: &ComplianceReport) -> QcResult<String>;
}

/// Trait for configuration providers.
///
/// Config providers can load configuration from different sources
/// (files, environment, remote URLs, etc.).
#[async_trait]
pub trait ConfigProvider: Send + Sync {
    /// Load configuration from this provider.
    async fn load(&self) -> QcResult<Config>;

    /// Check if this provider has configuration available.
    fn is_available(&self) -> bool;

    /// Priority for merging (higher = applied later).
    fn priority(&self) -> u8;
}
