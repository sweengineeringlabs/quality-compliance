//! Cargo audit analyzer for dependency vulnerability checking.

use async_trait::async_trait;
use serde::Deserialize;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;
use tracing::{debug, warn};

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that checks for known vulnerabilities using cargo-audit.
pub struct CargoAuditAnalyzer {
    id: String,
}

impl CargoAuditAnalyzer {
    /// Create a new cargo-audit analyzer.
    pub fn new() -> Self {
        Self {
            id: "cargo-audit".to_string(),
        }
    }

    /// Parse cargo audit JSON output.
    fn parse_audit_output(&self, output: &str, config: &Config) -> Vec<Finding> {
        let mut findings = Vec::new();

        // Try to parse as JSON
        let report: Result<AuditReport, _> = serde_json::from_str(output);

        match report {
            Ok(report) => {
                for vuln in report.vulnerabilities.list {
                    // Check if this advisory is ignored
                    if config.security.cargo_audit.ignore.contains(&vuln.advisory.id) {
                        debug!(advisory = %vuln.advisory.id, "ignoring advisory");
                        continue;
                    }

                    let severity = match vuln.advisory.severity.as_deref() {
                        Some("critical") | Some("high") => Severity::Error,
                        Some("medium") => Severity::Warning,
                        _ => Severity::Advisory,
                    };

                    findings.push(Finding {
                        id: format!("cargo-audit/{}", vuln.advisory.id),
                        message: format!(
                            "{}: {} ({})",
                            vuln.package.name, vuln.advisory.title, vuln.advisory.id
                        ),
                        severity,
                        dimension: Dimension::Security,
                        location: Some(Location {
                            file: "Cargo.lock".to_string(),
                            line: None,
                            column: None,
                        }),
                        rule: Some(vuln.advisory.id.clone()),
                        suggestion: vuln.advisory.url.clone(),
                    });
                }
            }
            Err(e) => {
                warn!(error = %e, "failed to parse cargo-audit output");
                // If we can't parse JSON, check if there's any output indicating vulnerabilities
                if output.contains("vulnerability") || output.contains("Vulnerability") {
                    findings.push(Finding {
                        id: "cargo-audit/parse-error".to_string(),
                        message: "Vulnerabilities detected but could not parse details".to_string(),
                        severity: Severity::Warning,
                        dimension: Dimension::Security,
                        location: None,
                        rule: None,
                        suggestion: Some("Run `cargo audit` manually for details".to_string()),
                    });
                }
            }
        }

        findings
    }
}

impl Default for CargoAuditAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for CargoAuditAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Cargo Audit Security Scanner"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Security
    }

    async fn is_available(&self) -> bool {
        // Check if cargo-audit is installed
        match Command::new("cargo")
            .args(["audit", "--version"])
            .output()
            .await
        {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    }

    async fn analyze(&self, project_path: &Path, config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();

        // Check if cargo-audit is enabled
        if !config.security.cargo_audit.enabled {
            return Ok(AnalysisResult {
                analyzer_id: self.id.clone(),
                dimension: Dimension::Security,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("cargo-audit checking disabled".to_string()),
            });
        }

        // Check if Cargo.lock exists
        let lock_file = project_path.join("Cargo.lock");
        if !lock_file.exists() {
            return Ok(AnalysisResult {
                analyzer_id: self.id.clone(),
                dimension: Dimension::Security,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("No Cargo.lock file found".to_string()),
            });
        }

        debug!(project = %project_path.display(), "running cargo audit");

        // Run cargo audit with JSON output
        let output = Command::new("cargo")
            .args(["audit", "--json"])
            .current_dir(project_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let findings = self.parse_audit_output(&stdout, config);

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Security,
            findings,
            duration_ms,
            success: true,
            message: None,
        })
    }
}

// JSON structures for parsing cargo-audit output

#[derive(Debug, Deserialize)]
struct AuditReport {
    vulnerabilities: VulnerabilityList,
}

#[derive(Debug, Deserialize)]
struct VulnerabilityList {
    list: Vec<Vulnerability>,
}

#[derive(Debug, Deserialize)]
struct Vulnerability {
    advisory: Advisory,
    package: Package,
}

#[derive(Debug, Deserialize)]
struct Advisory {
    id: String,
    title: String,
    severity: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    #[allow(dead_code)]
    version: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cargo_audit_analyzer_id() {
        let analyzer = CargoAuditAnalyzer::new();
        assert_eq!(analyzer.id(), "cargo-audit");
        assert_eq!(analyzer.dimension(), Dimension::Security);
    }
}
