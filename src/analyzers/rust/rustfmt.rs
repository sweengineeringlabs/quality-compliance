//! Rustfmt analyzer for Rust code style checking.

use async_trait::async_trait;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;
use tracing::debug;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that checks Rust code formatting using rustfmt.
pub struct RustfmtAnalyzer {
    id: String,
}

impl RustfmtAnalyzer {
    /// Create a new rustfmt analyzer.
    pub fn new() -> Self {
        Self {
            id: "rustfmt".to_string(),
        }
    }

    /// Parse rustfmt diff output to extract findings.
    fn parse_diff_output(&self, output: &str, project_path: &Path) -> Vec<Finding> {
        let mut findings = Vec::new();
        let mut current_file: Option<String> = None;
        let mut current_line: Option<u32> = None;

        for line in output.lines() {
            // Parse diff headers like "Diff in /path/to/file.rs at line 42:"
            if line.starts_with("Diff in ") {
                if let Some(rest) = line.strip_prefix("Diff in ") {
                    // Extract file path and line number
                    if let Some((file_part, line_part)) = rest.rsplit_once(" at line ") {
                        current_file = Some(file_part.to_string());
                        current_line = line_part
                            .trim_end_matches(':')
                            .parse()
                            .ok();
                    }
                }
            }
            // Alternative format: "--- a/src/file.rs"
            else if line.starts_with("--- a/") || line.starts_with("+++ b/") {
                let path = line
                    .strip_prefix("--- a/")
                    .or_else(|| line.strip_prefix("+++ b/"))
                    .map(|p| project_path.join(p).display().to_string());
                if let Some(p) = path {
                    current_file = Some(p);
                }
            }
            // Parse hunk headers like "@@ -10,5 +10,6 @@"
            else if line.starts_with("@@ ") {
                if let Some(end) = line.find(" @@") {
                    let hunk = &line[3..end];
                    // Extract the starting line from "+N,M" part
                    if let Some(plus_part) = hunk.split(' ').nth(1) {
                        let line_str = plus_part
                            .strip_prefix('+')
                            .unwrap_or(plus_part)
                            .split(',')
                            .next()
                            .unwrap_or("1");
                        current_line = line_str.parse().ok();
                    }
                }
            }
        }

        // If we found any diff output, create a finding
        if !output.trim().is_empty() && current_file.is_some() {
            findings.push(Finding {
                id: "rustfmt/formatting".to_string(),
                message: "Code is not formatted according to rustfmt style".to_string(),
                severity: Severity::Warning,
                dimension: Dimension::Style,
                location: Some(Location {
                    file: current_file.unwrap_or_default(),
                    line: current_line,
                    column: None,
                }),
                rule: Some("rustfmt".to_string()),
                suggestion: Some("Run `cargo fmt` to fix formatting".to_string()),
            });
        }

        // For simple cases where we just know there's a diff but no detailed info
        if findings.is_empty() && !output.trim().is_empty() {
            findings.push(Finding {
                id: "rustfmt/formatting".to_string(),
                message: "Code formatting issues detected".to_string(),
                severity: Severity::Warning,
                dimension: Dimension::Style,
                location: None,
                rule: Some("rustfmt".to_string()),
                suggestion: Some("Run `cargo fmt` to fix formatting".to_string()),
            });
        }

        findings
    }
}

impl Default for RustfmtAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for RustfmtAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Rustfmt Style Checker"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Style
    }

    async fn is_available(&self) -> bool {
        // Check if rustfmt is available
        match Command::new("rustfmt").arg("--version").output().await {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    }

    async fn analyze(&self, project_path: &Path, config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();

        // Check if rustfmt is enabled
        if !config.style.rustfmt.enabled {
            return Ok(AnalysisResult {
                analyzer_id: self.id.clone(),
                dimension: Dimension::Style,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("rustfmt checking disabled".to_string()),
            });
        }

        debug!(project = %project_path.display(), "running rustfmt check");

        // Run cargo fmt --check to see if there are formatting issues
        let output = Command::new("cargo")
            .args(["fmt", "--", "--check"])
            .current_dir(project_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        let findings = if output.status.success() {
            // No formatting issues
            Vec::new()
        } else {
            // Parse the diff output
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let combined = format!("{}\n{}", stdout, stderr);
            self.parse_diff_output(&combined, project_path)
        };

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rustfmt_analyzer_id() {
        let analyzer = RustfmtAnalyzer::new();
        assert_eq!(analyzer.id(), "rustfmt");
        assert_eq!(analyzer.dimension(), Dimension::Style);
    }
}
