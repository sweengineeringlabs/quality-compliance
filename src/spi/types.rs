//! Core types for the quality compliance system.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Quality dimension categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Dimension {
    /// Code style and formatting.
    #[default]
    Style,
    /// Security vulnerabilities and best practices.
    Security,
    /// Architectural rules and layer violations.
    Architecture,
    /// Documentation coverage and quality.
    Documentation,
    /// Test coverage and quality.
    Testing,
    /// Code complexity metrics.
    Complexity,
    /// Dependency management.
    Dependencies,
}

impl std::fmt::Display for Dimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Style => write!(f, "style"),
            Self::Security => write!(f, "security"),
            Self::Architecture => write!(f, "architecture"),
            Self::Documentation => write!(f, "documentation"),
            Self::Testing => write!(f, "testing"),
            Self::Complexity => write!(f, "complexity"),
            Self::Dependencies => write!(f, "dependencies"),
        }
    }
}


/// Severity level for findings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Informational, no action required.
    Advisory,
    /// Should be fixed, but not blocking.
    Warning,
    /// Must be fixed, blocks compliance.
    Error,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Advisory => write!(f, "advisory"),
            Self::Warning => write!(f, "warning"),
            Self::Error => write!(f, "error"),
        }
    }
}

/// Enforcement policy for a dimension or rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Policy {
    /// Report findings but don't affect exit code.
    Advisory,
    /// Report findings as warnings.
    #[default]
    Warning,
    /// Report findings as errors (affects exit code).
    Error,
}

impl std::fmt::Display for Policy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Advisory => write!(f, "advisory"),
            Self::Warning => write!(f, "warning"),
            Self::Error => write!(f, "error"),
        }
    }
}

/// Location in source code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    /// File path.
    pub file: String,
    /// Line number (1-indexed), if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Column number (1-indexed), if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
}

/// A single compliance finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    /// Unique identifier for this finding.
    pub id: String,

    /// Human-readable description of the issue.
    pub message: String,

    /// Severity level.
    pub severity: Severity,

    /// Quality dimension this finding belongs to.
    pub dimension: Dimension,

    /// Location in source code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,

    /// Rule that generated this finding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,

    /// Suggested fix, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

/// Result from running an analyzer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnalysisResult {
    /// The analyzer that produced this result.
    pub analyzer_id: String,

    /// Quality dimension.
    pub dimension: Dimension,

    /// List of findings.
    pub findings: Vec<Finding>,

    /// Duration of analysis in milliseconds.
    pub duration_ms: u64,

    /// Whether the analyzer ran successfully.
    pub success: bool,

    /// Optional message (error or info).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl AnalysisResult {
    /// Create a successful result.
    pub fn success(
        analyzer_id: impl Into<String>,
        dimension: Dimension,
        findings: Vec<Finding>,
        duration_ms: u64,
    ) -> Self {
        Self {
            analyzer_id: analyzer_id.into(),
            dimension,
            findings,
            duration_ms,
            success: true,
            message: None,
        }
    }

    /// Create a failed result.
    pub fn failure(
        analyzer_id: impl Into<String>,
        dimension: Dimension,
        error: impl Into<String>,
    ) -> Self {
        Self {
            analyzer_id: analyzer_id.into(),
            dimension,
            findings: Vec::new(),
            duration_ms: 0,
            success: false,
            message: Some(error.into()),
        }
    }

    /// Count findings by severity.
    pub fn count_by_severity(&self, severity: Severity) -> usize {
        self.findings.iter().filter(|f| f.severity == severity).count()
    }
}

/// Aggregated compliance report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComplianceReport {
    /// Project name or path.
    pub project: String,

    /// Overall compliance score (0-100).
    pub score: u8,

    /// Results from each analyzer.
    pub results: Vec<AnalysisResult>,

    /// Summary counts.
    pub summary: ReportSummary,

    /// Total duration in milliseconds.
    pub duration_ms: u64,

    /// Timestamp of report generation.
    pub timestamp: String,
}

/// Summary statistics for a report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportSummary {
    /// Total number of findings.
    pub total_findings: usize,

    /// Findings by severity.
    pub by_severity: SeverityCounts,

    /// Findings by dimension.
    pub by_dimension: HashMap<Dimension, usize>,
}

/// Counts by severity level.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeverityCounts {
    pub advisory: usize,
    pub warning: usize,
    pub error: usize,
}

impl SeverityCounts {
    /// Get count for a specific severity.
    pub fn get(&self, severity: Severity) -> usize {
        match severity {
            Severity::Advisory => self.advisory,
            Severity::Warning => self.warning,
            Severity::Error => self.error,
        }
    }

    /// Increment count for a severity.
    pub fn increment(&mut self, severity: Severity) {
        match severity {
            Severity::Advisory => self.advisory += 1,
            Severity::Warning => self.warning += 1,
            Severity::Error => self.error += 1,
        }
    }
}

/// Output format for reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Human-readable text with colors.
    #[default]
    Text,
    /// JSON format.
    Json,
    /// SARIF format (future).
    Sarif,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            "sarif" => Ok(Self::Sarif),
            _ => Err(format!("unknown output format: {}", s)),
        }
    }
}
