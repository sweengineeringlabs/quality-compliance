//! Plain text reporter with colored terminal output.

use colored::Colorize;

use crate::api::Reporter;
use crate::spi::{ComplianceReport, OutputFormat, QcResult, Severity};

/// Text reporter for terminal output.
pub struct TextReporter {
    /// Whether to use colors in output.
    use_colors: bool,
}

impl TextReporter {
    /// Create a new text reporter.
    pub fn new(use_colors: bool) -> Self {
        Self { use_colors }
    }

    fn format_severity(&self, severity: Severity) -> String {
        let label = match severity {
            Severity::Error => "ERROR",
            Severity::Warning => "WARN",
            Severity::Advisory => "INFO",
        };

        if self.use_colors {
            match severity {
                Severity::Error => label.red().bold().to_string(),
                Severity::Warning => label.yellow().to_string(),
                Severity::Advisory => label.blue().to_string(),
            }
        } else {
            label.to_string()
        }
    }

    fn format_score(&self, score: u8) -> String {
        let score_str = format!("{}/100", score);
        if self.use_colors {
            if score >= 90 {
                score_str.green().bold().to_string()
            } else if score >= 70 {
                score_str.yellow().to_string()
            } else {
                score_str.red().bold().to_string()
            }
        } else {
            score_str
        }
    }
}

impl Default for TextReporter {
    fn default() -> Self {
        Self::new(true)
    }
}

impl Reporter for TextReporter {
    fn format(&self) -> OutputFormat {
        OutputFormat::Text
    }

    fn render(&self, report: &ComplianceReport) -> QcResult<String> {
        let mut output = String::new();

        // Header
        let header = "Quality Compliance Report";
        if self.use_colors {
            output.push_str(&format!("\n{}\n", header.bold()));
        } else {
            output.push_str(&format!("\n{}\n", header));
        }
        output.push_str(&"=".repeat(50));
        output.push('\n');

        // Project info
        output.push_str(&format!("Project: {}\n", report.project));
        output.push_str(&format!("Score:   {}\n", self.format_score(report.score)));
        output.push_str(&format!("Time:    {}ms\n", report.duration_ms));
        output.push('\n');

        // Summary
        output.push_str("Summary\n");
        output.push_str(&"-".repeat(50));
        output.push('\n');
        output.push_str(&format!(
            "  Errors:    {}\n",
            report.summary.by_severity.error
        ));
        output.push_str(&format!(
            "  Warnings:  {}\n",
            report.summary.by_severity.warning
        ));
        output.push_str(&format!(
            "  Advisories: {}\n",
            report.summary.by_severity.advisory
        ));
        output.push('\n');

        // Findings by analyzer
        for result in &report.results {
            if result.findings.is_empty() {
                continue;
            }

            let analyzer_header = format!("[{}] {}", result.dimension, result.analyzer_id);
            if self.use_colors {
                output.push_str(&format!("{}\n", analyzer_header.cyan()));
            } else {
                output.push_str(&format!("{}\n", analyzer_header));
            }
            output.push_str(&"-".repeat(50));
            output.push('\n');

            for finding in &result.findings {
                let severity = self.format_severity(finding.severity);
                let location = finding
                    .location
                    .as_ref()
                    .map(|l| format!("{}:{}", l.file, l.line.unwrap_or(0)))
                    .unwrap_or_default();

                output.push_str(&format!(
                    "  {} {} {}\n",
                    severity, location, finding.message
                ));
            }
            output.push('\n');
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_reporter_no_colors() {
        let reporter = TextReporter::new(false);
        assert_eq!(reporter.format(), OutputFormat::Text);
    }
}
