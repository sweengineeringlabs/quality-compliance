//! Analysis engine that orchestrates analyzers.

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use tracing::{debug, info, warn};

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, ComplianceReport, QcResult, ReportSummary};

/// Analysis engine that coordinates multiple analyzers.
pub struct Engine {
    /// Registered analyzers.
    analyzers: Vec<Arc<dyn Analyzer>>,
}

impl Engine {
    /// Create a new engine with no analyzers.
    pub fn new() -> Self {
        Self {
            analyzers: Vec::new(),
        }
    }

    /// Register an analyzer.
    pub fn register(&mut self, analyzer: Arc<dyn Analyzer>) {
        self.analyzers.push(analyzer);
    }

    /// Register multiple analyzers.
    pub fn register_all(&mut self, analyzers: Vec<Arc<dyn Analyzer>>) {
        self.analyzers.extend(analyzers);
    }

    /// Get all registered analyzers.
    pub fn analyzers(&self) -> &[Arc<dyn Analyzer>] {
        &self.analyzers
    }

    /// Run all enabled analyzers and produce a compliance report.
    pub async fn analyze(&self, project_path: &Path, config: &Config) -> QcResult<ComplianceReport> {
        let start = Instant::now();
        let mut results = Vec::new();

        info!(project = %project_path.display(), "starting analysis");

        for analyzer in &self.analyzers {
            let dimension = analyzer.dimension();

            // Skip disabled dimensions
            if !config.is_dimension_enabled(dimension) {
                debug!(analyzer = analyzer.id(), dimension = %dimension, "skipping disabled dimension");
                continue;
            }

            // Check if analyzer is available
            if !analyzer.is_available().await {
                warn!(
                    analyzer = analyzer.id(),
                    "analyzer not available, skipping"
                );
                results.push(AnalysisResult::failure(
                    analyzer.id(),
                    dimension,
                    "analyzer not available (required tool not installed?)",
                ));
                continue;
            }

            debug!(analyzer = analyzer.id(), "running analyzer");
            let result = analyzer.analyze(project_path, config).await;

            match result {
                Ok(r) => {
                    info!(
                        analyzer = analyzer.id(),
                        findings = r.findings.len(),
                        duration_ms = r.duration_ms,
                        "analyzer completed"
                    );
                    results.push(r);
                }
                Err(e) => {
                    warn!(analyzer = analyzer.id(), error = %e, "analyzer failed");
                    results.push(AnalysisResult::failure(analyzer.id(), dimension, e.to_string()));
                }
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let report = self.build_report(project_path, results, duration_ms);

        info!(
            score = report.score,
            errors = report.summary.by_severity.error,
            warnings = report.summary.by_severity.warning,
            duration_ms = duration_ms,
            "analysis complete"
        );

        Ok(report)
    }

    /// Build a compliance report from analysis results.
    fn build_report(
        &self,
        project_path: &Path,
        results: Vec<AnalysisResult>,
        duration_ms: u64,
    ) -> ComplianceReport {
        let mut summary = ReportSummary::default();

        // Aggregate findings
        for result in &results {
            for finding in &result.findings {
                summary.total_findings += 1;
                summary.by_severity.increment(finding.severity);
                *summary.by_dimension.entry(finding.dimension).or_insert(0) += 1;
            }
        }

        // Calculate score (simple formula: 100 - weighted penalties)
        let score = Self::calculate_score(&summary);

        ComplianceReport {
            project: project_path.display().to_string(),
            score,
            results,
            summary,
            duration_ms,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Calculate compliance score from summary.
    fn calculate_score(summary: &ReportSummary) -> u8 {
        // Simple scoring: start at 100, deduct points
        // Error: -10 points each
        // Warning: -2 points each
        // Advisory: -0.5 points each
        let error_penalty = summary.by_severity.error as f64 * 10.0;
        let warning_penalty = summary.by_severity.warning as f64 * 2.0;
        let advisory_penalty = summary.by_severity.advisory as f64 * 0.5;

        let total_penalty = error_penalty + warning_penalty + advisory_penalty;
        let score = (100.0 - total_penalty).clamp(0.0, 100.0);

        score as u8
    }

    /// Check if the report passes compliance thresholds.
    pub fn check_thresholds(&self, report: &ComplianceReport, config: &Config) -> ComplianceStatus {
        let thresholds = &config.compliance.thresholds;

        if report.summary.by_severity.error > thresholds.max_errors {
            return ComplianceStatus::Failed {
                reason: format!(
                    "too many errors: {} (max: {})",
                    report.summary.by_severity.error, thresholds.max_errors
                ),
            };
        }

        if report.summary.by_severity.warning > thresholds.max_warnings {
            return ComplianceStatus::Failed {
                reason: format!(
                    "too many warnings: {} (max: {})",
                    report.summary.by_severity.warning, thresholds.max_warnings
                ),
            };
        }

        if report.score < thresholds.min_score {
            return ComplianceStatus::Failed {
                reason: format!(
                    "score too low: {} (min: {})",
                    report.score, thresholds.min_score
                ),
            };
        }

        ComplianceStatus::Passed
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of compliance threshold check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComplianceStatus {
    /// All thresholds passed.
    Passed,
    /// One or more thresholds failed.
    Failed { reason: String },
}

impl ComplianceStatus {
    /// Check if compliance passed.
    pub fn is_passed(&self) -> bool {
        matches!(self, Self::Passed)
    }

    /// Get the exit code for this status.
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Passed => 0,
            Self::Failed { .. } => 1,
        }
    }
}
