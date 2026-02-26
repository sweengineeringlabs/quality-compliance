//! Outdated dependencies analyzer using cargo-outdated.

use async_trait::async_trait;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;
use tracing::debug;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that checks for outdated dependencies.
pub struct OutdatedDepsAnalyzer {
    id: String,
}

impl OutdatedDepsAnalyzer {
    /// Create a new outdated dependencies analyzer.
    pub fn new() -> Self {
        Self {
            id: "outdated-deps".to_string(),
        }
    }

    /// Parse cargo-outdated output.
    fn parse_output(&self, output: &str) -> Vec<Finding> {
        let mut findings = Vec::new();

        // cargo-outdated output format:
        // Name             Project  Compat  Latest  Kind    Platform
        // ----             -------  ------  ------  ----    --------
        // colored          2.1.0    2.2.0   2.2.0   Normal  ---

        for line in output.lines().skip(2) {
            // Skip header lines
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let name = parts[0];
                let current = parts[1];
                let _compat = parts[2];
                let latest = parts[3];

                // Skip if already up to date
                if current == latest || latest == "---" {
                    continue;
                }

                // Determine severity based on version difference
                let severity = if is_major_update(current, latest) {
                    Severity::Warning
                } else {
                    Severity::Advisory
                };

                findings.push(Finding {
                    id: format!("outdated-deps/{}", name),
                    message: format!(
                        "Dependency '{}' is outdated: {} -> {}",
                        name, current, latest
                    ),
                    severity,
                    dimension: Dimension::Dependencies,
                    location: Some(Location {
                        file: "Cargo.toml".to_string(),
                        line: None,
                        column: None,
                    }),
                    rule: Some("outdated-dependency".to_string()),
                    suggestion: Some(format!("Run `cargo update -p {}`", name)),
                });
            }
        }

        findings
    }
}

/// Check if this is a major version update (breaking change potential).
fn is_major_update(current: &str, latest: &str) -> bool {
    let current_major = current.split('.').next().unwrap_or("0");
    let latest_major = latest.split('.').next().unwrap_or("0");

    current_major != latest_major && current_major != "0"
}

impl Default for OutdatedDepsAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for OutdatedDepsAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Outdated Dependencies Checker"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Dependencies
    }

    async fn is_available(&self) -> bool {
        // Check if cargo-outdated is installed
        match Command::new("cargo")
            .args(["outdated", "--version"])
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
                dimension: Dimension::Dependencies,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("No Cargo.toml found".to_string()),
            });
        }

        debug!(project = %project_path.display(), "running cargo outdated");

        // Run cargo outdated
        let output = Command::new("cargo")
            .args(["outdated", "--root-deps-only"])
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
            dimension: Dimension::Dependencies,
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
    fn test_outdated_deps_analyzer_id() {
        let analyzer = OutdatedDepsAnalyzer::new();
        assert_eq!(analyzer.id(), "outdated-deps");
        assert_eq!(analyzer.dimension(), Dimension::Dependencies);
    }

    #[test]
    fn test_is_major_update() {
        assert!(is_major_update("1.0.0", "2.0.0"));
        assert!(!is_major_update("1.0.0", "1.1.0"));
        assert!(!is_major_update("0.1.0", "0.2.0")); // 0.x is not considered major
    }
}
