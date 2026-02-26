//! JSON reporter for machine-readable output.

use crate::api::Reporter;
use crate::spi::{ComplianceReport, OutputFormat, QcResult};

/// JSON reporter for CI/CD integration.
pub struct JsonReporter {
    /// Whether to pretty-print the output.
    pretty: bool,
}

impl JsonReporter {
    /// Create a new JSON reporter.
    pub fn new(pretty: bool) -> Self {
        Self { pretty }
    }
}

impl Default for JsonReporter {
    fn default() -> Self {
        Self::new(true)
    }
}

impl Reporter for JsonReporter {
    fn format(&self) -> OutputFormat {
        OutputFormat::Json
    }

    fn render(&self, report: &ComplianceReport) -> QcResult<String> {
        let json = if self.pretty {
            serde_json::to_string_pretty(report)?
        } else {
            serde_json::to_string(report)?
        };
        Ok(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_reporter_format() {
        let reporter = JsonReporter::new(true);
        assert_eq!(reporter.format(), OutputFormat::Json);
    }
}
