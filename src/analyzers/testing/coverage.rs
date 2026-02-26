//! Test coverage analyzer using cargo-tarpaulin.

use async_trait::async_trait;
use serde::Deserialize;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;
use tracing::debug;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that checks test coverage using cargo-tarpaulin.
pub struct TestCoverageAnalyzer {
    id: String,
}

impl TestCoverageAnalyzer {
    /// Create a new test coverage analyzer.
    pub fn new() -> Self {
        Self {
            id: "test-coverage".to_string(),
        }
    }

    /// Parse tarpaulin JSON output.
    fn parse_output(&self, output: &str, min_coverage: u8) -> Vec<Finding> {
        let mut findings = Vec::new();

        // Try to parse JSON output
        let report: Result<TarpaulinReport, _> = serde_json::from_str(output);

        match report {
            Ok(report) => {
                // Check overall coverage
                let coverage_pct = (report.coverage * 100.0) as u8;

                if coverage_pct < min_coverage {
                    findings.push(Finding {
                        id: "test-coverage/below-threshold".to_string(),
                        message: format!(
                            "Test coverage is {}% (minimum: {}%)",
                            coverage_pct, min_coverage
                        ),
                        severity: Severity::Warning,
                        dimension: Dimension::Testing,
                        location: None,
                        rule: Some("min-coverage".to_string()),
                        suggestion: Some("Add more tests to increase coverage".to_string()),
                    });
                }

                // Report files with zero coverage
                for file in &report.files {
                    if file.covered == 0 && file.coverable > 0 {
                        findings.push(Finding {
                            id: "test-coverage/uncovered-file".to_string(),
                            message: format!(
                                "File has 0% coverage ({} uncovered lines)",
                                file.coverable
                            ),
                            severity: Severity::Advisory,
                            dimension: Dimension::Testing,
                            location: Some(Location {
                                file: file.path.clone(),
                                line: None,
                                column: None,
                            }),
                            rule: Some("file-coverage".to_string()),
                            suggestion: Some("Consider adding tests for this file".to_string()),
                        });
                    }
                }
            }
            Err(_) => {
                // If we can't parse JSON, try to extract coverage from text output
                // Format: "Coverage: XX.XX%"
                if let Some(coverage_line) = output.lines().find(|l| l.contains("Coverage:")) {
                    if let Some(pct_str) = coverage_line
                        .split("Coverage:")
                        .nth(1)
                        .and_then(|s| s.trim().strip_suffix('%'))
                    {
                        if let Ok(coverage) = pct_str.parse::<f64>() {
                            let coverage_pct = coverage as u8;
                            if coverage_pct < min_coverage {
                                findings.push(Finding {
                                    id: "test-coverage/below-threshold".to_string(),
                                    message: format!(
                                        "Test coverage is {}% (minimum: {}%)",
                                        coverage_pct, min_coverage
                                    ),
                                    severity: Severity::Warning,
                                    dimension: Dimension::Testing,
                                    location: None,
                                    rule: Some("min-coverage".to_string()),
                                    suggestion: Some("Add more tests to increase coverage".to_string()),
                                });
                            }
                        }
                    }
                }
            }
        }

        findings
    }
}

impl Default for TestCoverageAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for TestCoverageAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Test Coverage Analyzer"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Testing
    }

    async fn is_available(&self) -> bool {
        // Check if cargo-tarpaulin is installed
        match Command::new("cargo")
            .args(["tarpaulin", "--version"])
            .output()
            .await
        {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    }

    async fn analyze(&self, project_path: &Path, config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();

        let min_coverage = config.testing.coverage.min;

        // Check if Cargo.toml exists
        let cargo_toml = project_path.join("Cargo.toml");
        if !cargo_toml.exists() {
            return Ok(AnalysisResult {
                analyzer_id: self.id.clone(),
                dimension: Dimension::Testing,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("No Cargo.toml found".to_string()),
            });
        }

        debug!(project = %project_path.display(), "running cargo tarpaulin");

        // Build exclude args
        let args = vec!["tarpaulin", "--out", "Json", "--output-dir", "target"];

        // Run cargo tarpaulin with JSON output
        let output = Command::new("cargo")
            .args(&args)
            .current_dir(project_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let _stderr = String::from_utf8_lossy(&output.stderr);

        // Tarpaulin outputs JSON to a file, but also prints summary to stderr
        // Try to read the JSON file first
        let json_path = project_path.join("target/tarpaulin-report.json");
        let json_content = if json_path.exists() {
            std::fs::read_to_string(&json_path).unwrap_or_default()
        } else {
            stdout.to_string()
        };

        let findings = self.parse_output(&json_content, min_coverage);

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Testing,
            findings,
            duration_ms,
            success: true,
            message: None,
        })
    }
}

// Tarpaulin JSON report structures

#[derive(Debug, Deserialize)]
struct TarpaulinReport {
    #[serde(default)]
    coverage: f64,
    #[serde(default)]
    files: Vec<FileCoverage>,
}

#[derive(Debug, Deserialize)]
struct FileCoverage {
    path: String,
    #[serde(default)]
    covered: usize,
    #[serde(default)]
    coverable: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coverage_analyzer_id() {
        let analyzer = TestCoverageAnalyzer::new();
        assert_eq!(analyzer.id(), "test-coverage");
        assert_eq!(analyzer.dimension(), Dimension::Testing);
    }
}
