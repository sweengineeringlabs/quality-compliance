//! Clippy analyzer - wraps `cargo clippy` for comprehensive Rust linting.
//!
//! Clippy provides 700+ lints covering:
//! - Correctness issues
//! - Performance improvements
//! - Style conventions
//! - Complexity warnings
//! - And much more
//!
//! This analyzer wraps Clippy and categorizes its output into our
//! quality dimensions.

use async_trait::async_trait;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;
use tracing::debug;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that runs `cargo clippy` for comprehensive Rust linting.
pub struct ClippyAnalyzer {
    id: String,
}

impl ClippyAnalyzer {
    /// Create a new Clippy analyzer.
    pub fn new() -> Self {
        Self {
            id: "clippy".to_string(),
        }
    }

    /// Parse clippy JSON output into findings.
    fn parse_output(&self, output: &str) -> Vec<Finding> {
        let mut findings = Vec::new();

        // Clippy with --message-format=json outputs one JSON object per line
        for line in output.lines() {
            if line.trim().is_empty() {
                continue;
            }

            // Parse each line as JSON
            let msg: Result<ClippyMessage, _> = serde_json::from_str(line);

            if let Ok(msg) = msg {
                // Only process compiler messages with "rendered" field
                if msg.reason != "compiler-message" {
                    continue;
                }

                if let Some(message) = msg.message {
                    // Skip non-clippy messages
                    let code = message.code.as_ref().map(|c| c.code.as_str()).unwrap_or("");
                    if !code.starts_with("clippy::") && message.level != "warning" && message.level != "error" {
                        continue;
                    }

                    // Determine severity
                    let severity = match message.level.as_str() {
                        "error" => Severity::Error,
                        "warning" => Severity::Warning,
                        _ => Severity::Advisory,
                    };

                    // Determine dimension based on lint category
                    let dimension = categorize_lint(code);

                    // Extract location
                    let location = message.spans.first().map(|span| Location {
                        file: span.file_name.clone(),
                        line: Some(span.line_start),
                        column: Some(span.column_start),
                    });

                    findings.push(Finding {
                        id: format!("clippy/{}", code),
                        message: message.message,
                        severity,
                        dimension,
                        location,
                        rule: Some(code.to_string()),
                        suggestion: message.rendered.clone(),
                    });
                }
            }
        }

        findings
    }
}

/// Categorize clippy lint into quality dimension.
fn categorize_lint(code: &str) -> Dimension {
    // Map clippy lint categories to our dimensions
    // See: https://rust-lang.github.io/rust-clippy/master/index.html

    if code.contains("complexity")
        || code.contains("cognitive_complexity")
        || code.contains("too_many_arguments")
        || code.contains("too_many_lines")
    {
        Dimension::Complexity
    } else if code.contains("doc") || code.contains("missing_docs") {
        Dimension::Documentation
    } else if code.contains("security")
        || code.contains("unsafe")
        || code.contains("unwrap")
    {
        Dimension::Security
    } else if code.contains("perf") {
        // Performance could be its own dimension, map to complexity for now
        Dimension::Complexity
    } else {
        // Default: most clippy lints are style-related
        Dimension::Style
    }
}

impl Default for ClippyAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for ClippyAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Clippy Linter"
    }

    fn dimension(&self) -> Dimension {
        // Clippy spans multiple dimensions, but primary is Style
        Dimension::Style
    }

    async fn is_available(&self) -> bool {
        // Check if clippy is available
        match Command::new("cargo")
            .args(["clippy", "--version"])
            .output()
            .await
        {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    }

    async fn analyze(&self, project_path: &Path, _config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();

        // Check if Cargo.toml exists
        let cargo_toml = project_path.join("Cargo.toml");
        if !cargo_toml.exists() {
            return Ok(AnalysisResult {
                analyzer_id: self.id.clone(),
                dimension: Dimension::Style,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("No Cargo.toml found".to_string()),
            });
        }

        debug!(project = %project_path.display(), "running cargo clippy");

        // Run cargo clippy with JSON output
        let output = Command::new("cargo")
            .args([
                "clippy",
                "--message-format=json",
                "--quiet",
                "--",
                "-W", "clippy::all",
            ])
            .current_dir(project_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let findings = self.parse_output(&stdout);

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Style,
            findings,
            duration_ms,
            success: true,
            message: None,
        })
    }
}

// JSON structures for parsing clippy output

#[derive(Debug, serde::Deserialize)]
struct ClippyMessage {
    reason: String,
    message: Option<CompilerMessage>,
}

#[derive(Debug, serde::Deserialize)]
struct CompilerMessage {
    level: String,
    message: String,
    code: Option<LintCode>,
    spans: Vec<Span>,
    rendered: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct LintCode {
    code: String,
}

#[derive(Debug, serde::Deserialize)]
struct Span {
    file_name: String,
    line_start: u32,
    column_start: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clippy_analyzer_id() {
        let analyzer = ClippyAnalyzer::new();
        assert_eq!(analyzer.id(), "clippy");
    }

    #[test]
    fn test_categorize_lint() {
        assert_eq!(categorize_lint("clippy::cognitive_complexity"), Dimension::Complexity);
        assert_eq!(categorize_lint("clippy::missing_docs"), Dimension::Documentation);
        assert_eq!(categorize_lint("clippy::unwrap_used"), Dimension::Security);
        assert_eq!(categorize_lint("clippy::needless_return"), Dimension::Style);
    }
}
