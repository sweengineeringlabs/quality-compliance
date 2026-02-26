//! Configuration system for the quality compliance tool.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::spi::{Dimension, Policy, QcError, QcResult};

/// Root configuration structure.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Compliance configuration section.
    #[serde(default)]
    pub compliance: ComplianceConfig,

    /// Style dimension configuration.
    #[serde(default)]
    pub style: StyleConfig,

    /// Security dimension configuration.
    #[serde(default)]
    pub security: SecurityConfig,

    /// Architecture dimension configuration.
    #[serde(default)]
    pub architecture: ArchitectureConfig,

    /// Testing dimension configuration.
    #[serde(default)]
    pub testing: TestingConfig,
}

impl Config {
    /// Load configuration from a file.
    pub fn from_file(path: &Path) -> QcResult<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::parse(&content)
    }

    /// Parse configuration from a TOML string.
    pub fn parse(content: &str) -> QcResult<Self> {
        toml::from_str(content).map_err(QcError::from)
    }

    /// Find and load configuration from the project directory.
    ///
    /// Searches for `compliance.toml` in the project directory
    /// and parent directories.
    pub fn find_and_load(project_path: &Path) -> QcResult<Self> {
        if let Some(config_path) = Self::find_config_file(project_path) {
            Self::from_file(&config_path)
        } else {
            // Return default config if no file found
            Ok(Self::default())
        }
    }

    /// Find the configuration file starting from the given path.
    pub fn find_config_file(start_path: &Path) -> Option<PathBuf> {
        let mut current = start_path.to_path_buf();
        loop {
            let config_path = current.join("compliance.toml");
            if config_path.exists() {
                return Some(config_path);
            }
            if !current.pop() {
                return None;
            }
        }
    }

    /// Check if a dimension is enabled.
    pub fn is_dimension_enabled(&self, dimension: Dimension) -> bool {
        match dimension {
            Dimension::Style => self.compliance.dimensions.style.enabled,
            Dimension::Security => self.compliance.dimensions.security.enabled,
            Dimension::Architecture => self.compliance.dimensions.architecture.enabled,
            Dimension::Documentation => self.compliance.dimensions.documentation.enabled,
            Dimension::Testing => self.compliance.dimensions.testing.enabled,
            Dimension::Complexity => self.compliance.dimensions.complexity.enabled,
            Dimension::Dependencies => self.compliance.dimensions.dependencies.enabled,
        }
    }

    /// Get the policy for a dimension.
    pub fn dimension_policy(&self, dimension: Dimension) -> Policy {
        match dimension {
            Dimension::Style => self.compliance.dimensions.style.policy,
            Dimension::Security => self.compliance.dimensions.security.policy,
            Dimension::Architecture => self.compliance.dimensions.architecture.policy,
            Dimension::Documentation => self.compliance.dimensions.documentation.policy,
            Dimension::Testing => self.compliance.dimensions.testing.policy,
            Dimension::Complexity => self.compliance.dimensions.complexity.policy,
            Dimension::Dependencies => self.compliance.dimensions.dependencies.policy,
        }
    }

    /// Generate default configuration TOML.
    pub fn default_toml() -> String {
        r#"# Quality Compliance Configuration
# https://github.com/your-org/quality-compliance

[compliance]
version = "1"
# extends = ["org-standard"]  # Inherit from organization profile

[compliance.policy]
default = "warning"  # advisory | warning | error

[compliance.dimensions]
style = { enabled = true, policy = "warning" }
security = { enabled = true, policy = "error" }
architecture = { enabled = false, policy = "warning" }
documentation = { enabled = false, policy = "advisory" }
testing = { enabled = false, policy = "warning" }
complexity = { enabled = false, policy = "advisory" }
dependencies = { enabled = false, policy = "warning" }

[compliance.thresholds]
min_score = 70
max_errors = 0
max_warnings = 50

# ─────────────────────────────────────────────────────────────────
# Style Configuration
# ─────────────────────────────────────────────────────────────────

[style]
# Rust-specific style settings
rustfmt = { enabled = true, edition = "2021" }

# ─────────────────────────────────────────────────────────────────
# Security Configuration
# ─────────────────────────────────────────────────────────────────

[security]
# Dependency vulnerability scanning
cargo_audit = { enabled = true }

# Secrets detection patterns
secrets = { enabled = true, patterns = ["API_KEY", "SECRET", "PASSWORD", "TOKEN"] }

# ─────────────────────────────────────────────────────────────────
# Architecture Configuration (disabled by default)
# ─────────────────────────────────────────────────────────────────

[architecture]
# Define allowed layer dependencies
# layers = ["api", "core", "spi"]
# allowed_dependencies = [
#     { from = "api", to = ["core"] },
#     { from = "core", to = ["spi"] },
# ]

# ─────────────────────────────────────────────────────────────────
# Testing Configuration (disabled by default)
# ─────────────────────────────────────────────────────────────────

[testing]
# coverage = { min = 70, exclude = ["tests/*", "benches/*"] }
"#
        .to_string()
    }
}

/// Main compliance configuration section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceConfig {
    /// Configuration schema version.
    #[serde(default = "default_version")]
    pub version: String,

    /// Profile(s) to extend.
    #[serde(default)]
    pub extends: Vec<String>,

    /// Policy settings.
    #[serde(default)]
    pub policy: PolicyConfig,

    /// Dimension enable/disable settings.
    #[serde(default)]
    pub dimensions: DimensionsConfig,

    /// Threshold settings.
    #[serde(default)]
    pub thresholds: ThresholdsConfig,
}

impl Default for ComplianceConfig {
    fn default() -> Self {
        Self {
            version: default_version(),
            extends: Vec::new(),
            policy: PolicyConfig::default(),
            dimensions: DimensionsConfig::default(),
            thresholds: ThresholdsConfig::default(),
        }
    }
}

fn default_version() -> String {
    "1".to_string()
}

/// Policy configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PolicyConfig {
    /// Default policy for all dimensions.
    #[serde(default)]
    pub default: Policy,
}

/// Per-dimension configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionsConfig {
    #[serde(default = "default_style_settings")]
    pub style: DimensionSettings,
    #[serde(default = "default_security_settings")]
    pub security: DimensionSettings,
    #[serde(default = "default_architecture_settings")]
    pub architecture: DimensionSettings,
    #[serde(default = "default_documentation_settings")]
    pub documentation: DimensionSettings,
    #[serde(default = "default_testing_settings")]
    pub testing: DimensionSettings,
    #[serde(default = "default_complexity_settings")]
    pub complexity: DimensionSettings,
    #[serde(default = "default_dependencies_settings")]
    pub dependencies: DimensionSettings,
}

fn default_style_settings() -> DimensionSettings {
    DimensionSettings { enabled: true, policy: Policy::Warning }
}

fn default_security_settings() -> DimensionSettings {
    DimensionSettings { enabled: true, policy: Policy::Error }
}

fn default_architecture_settings() -> DimensionSettings {
    DimensionSettings { enabled: false, policy: Policy::Warning }
}

fn default_documentation_settings() -> DimensionSettings {
    DimensionSettings { enabled: false, policy: Policy::Advisory }
}

fn default_testing_settings() -> DimensionSettings {
    DimensionSettings { enabled: false, policy: Policy::Warning }
}

fn default_complexity_settings() -> DimensionSettings {
    DimensionSettings { enabled: false, policy: Policy::Advisory }
}

fn default_dependencies_settings() -> DimensionSettings {
    DimensionSettings { enabled: false, policy: Policy::Warning }
}

impl Default for DimensionsConfig {
    fn default() -> Self {
        Self {
            style: default_style_settings(),
            security: default_security_settings(),
            architecture: default_architecture_settings(),
            documentation: default_documentation_settings(),
            testing: default_testing_settings(),
            complexity: default_complexity_settings(),
            dependencies: default_dependencies_settings(),
        }
    }
}

/// Settings for a single dimension.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionSettings {
    /// Whether this dimension is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Enforcement policy for this dimension.
    #[serde(default)]
    pub policy: Policy,
}

fn default_true() -> bool {
    true
}

/// Threshold configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThresholdsConfig {
    /// Minimum overall compliance score (0-100).
    #[serde(default = "default_min_score")]
    pub min_score: u8,

    /// Maximum allowed errors (0 = none allowed).
    #[serde(default)]
    pub max_errors: usize,

    /// Maximum allowed warnings.
    #[serde(default = "default_max_warnings")]
    pub max_warnings: usize,
}

impl Default for ThresholdsConfig {
    fn default() -> Self {
        Self {
            min_score: default_min_score(),
            max_errors: 0,
            max_warnings: default_max_warnings(),
        }
    }
}

fn default_min_score() -> u8 {
    70
}

fn default_max_warnings() -> usize {
    50
}

/// Style dimension configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleConfig {
    /// Rustfmt configuration.
    #[serde(default)]
    pub rustfmt: RustfmtConfig,
}

/// Rustfmt analyzer configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustfmtConfig {
    /// Whether rustfmt checking is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Rust edition.
    #[serde(default = "default_edition")]
    pub edition: String,
}

impl Default for RustfmtConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            edition: default_edition(),
        }
    }
}

fn default_edition() -> String {
    "2021".to_string()
}

/// Security dimension configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// Cargo audit configuration.
    #[serde(default)]
    pub cargo_audit: CargoAuditConfig,

    /// Secrets detection configuration.
    #[serde(default)]
    pub secrets: SecretsConfig,
}

/// Cargo audit analyzer configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoAuditConfig {
    /// Whether cargo-audit is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Advisories to ignore.
    #[serde(default)]
    pub ignore: Vec<String>,
}

impl Default for CargoAuditConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            ignore: Vec::new(),
        }
    }
}

/// Secrets detection configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretsConfig {
    /// Whether secrets detection is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Patterns to search for.
    #[serde(default = "default_secret_patterns")]
    pub patterns: Vec<String>,
}

impl Default for SecretsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            patterns: default_secret_patterns(),
        }
    }
}

fn default_secret_patterns() -> Vec<String> {
    vec![
        "API_KEY".to_string(),
        "SECRET".to_string(),
        "PASSWORD".to_string(),
        "TOKEN".to_string(),
        "PRIVATE_KEY".to_string(),
    ]
}

/// Architecture dimension configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArchitectureConfig {
    /// Defined layers.
    #[serde(default)]
    pub layers: Vec<String>,

    /// Allowed dependencies between layers.
    #[serde(default)]
    pub allowed_dependencies: Vec<LayerDependency>,
}

/// Layer dependency rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDependency {
    /// Source layer.
    pub from: String,

    /// Allowed target layers.
    pub to: Vec<String>,
}

/// Testing dimension configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TestingConfig {
    /// Coverage configuration.
    #[serde(default)]
    pub coverage: CoverageConfig,
}

/// Code coverage configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageConfig {
    /// Minimum coverage percentage.
    #[serde(default = "default_min_coverage")]
    pub min: u8,

    /// Paths to exclude from coverage.
    #[serde(default)]
    pub exclude: Vec<String>,
}

impl Default for CoverageConfig {
    fn default() -> Self {
        Self {
            min: default_min_coverage(),
            exclude: vec!["tests/*".to_string(), "benches/*".to_string()],
        }
    }
}

fn default_min_coverage() -> u8 {
    70
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.is_dimension_enabled(Dimension::Style));
        assert!(config.is_dimension_enabled(Dimension::Security));
        assert!(!config.is_dimension_enabled(Dimension::Architecture));
    }

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
            [compliance]
            version = "1"
        "#;
        let config = Config::parse(toml).unwrap();
        assert_eq!(config.compliance.version, "1");
    }

    #[test]
    fn test_parse_full_config() {
        let toml = r#"
            [compliance]
            version = "1"

            [compliance.dimensions]
            style = { enabled = true, policy = "error" }
            security = { enabled = true, policy = "error" }

            [style]
            rustfmt = { enabled = true, edition = "2021" }
        "#;
        let config = Config::parse(toml).unwrap();
        assert!(config.style.rustfmt.enabled);
        assert_eq!(config.style.rustfmt.edition, "2021");
    }
}
