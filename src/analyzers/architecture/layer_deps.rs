//! Layer dependency analyzer for enforcing architectural boundaries.

use async_trait::async_trait;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Instant;
use tracing::debug;
use walkdir::WalkDir;

use crate::api::Analyzer;
use crate::core::config::Config;
use crate::spi::{AnalysisResult, Dimension, Finding, Location, QcResult, Severity};

/// Analyzer that enforces layer dependency rules.
///
/// Checks that modules only import from allowed layers based on
/// configuration. For example, ensuring `api` layer doesn't
/// directly import from `spi` internals.
pub struct LayerDependencyAnalyzer {
    id: String,
}

impl LayerDependencyAnalyzer {
    /// Create a new layer dependency analyzer.
    pub fn new() -> Self {
        Self {
            id: "layer-deps".to_string(),
        }
    }

    /// Parse use statements from a Rust file.
    fn extract_imports(&self, content: &str) -> Vec<String> {
        let mut imports = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();

            // Match "use crate::..." or "use super::..." or "use module::..."
            if trimmed.starts_with("use ") {
                // Extract the module path
                if let Some(_path) = trimmed
                    .strip_prefix("use ")
                    .and_then(|s| s.split(';').next())
                    .and_then(|s| s.split("::").next())
                {
                    // Handle "use crate::module" -> extract "module"
                    if trimmed.contains("crate::") {
                        if let Some(module) = trimmed
                            .split("crate::")
                            .nth(1)
                            .and_then(|s| s.split("::").next())
                            .and_then(|s| s.split(';').next())
                            .and_then(|s| s.split(':').next())
                        {
                            imports.push(module.trim().to_string());
                        }
                    }
                }
            }

            // Also check mod statements for re-exports
            if trimmed.starts_with("mod ") {
                if let Some(module) = trimmed
                    .strip_prefix("mod ")
                    .and_then(|s| s.split(';').next())
                    .map(|s| s.trim())
                {
                    imports.push(module.to_string());
                }
            }
        }

        imports
    }

    /// Determine which layer a file belongs to.
    fn get_layer(&self, file_path: &Path, layers: &[String]) -> Option<String> {
        let path_str = file_path.to_string_lossy();

        for layer in layers {
            // Check if path contains /layer/ or \layer\ or /layer.rs
            if path_str.contains(&format!("/{}/", layer))
                || path_str.contains(&format!("\\{}\\", layer))
                || path_str.contains(&format!("/{}.rs", layer))
                || path_str.contains(&format!("\\{}.rs", layer))
            {
                return Some(layer.clone());
            }
        }

        None
    }

    /// Check if an import violates layer rules.
    fn check_violation(
        &self,
        from_layer: &str,
        imported_module: &str,
        allowed_deps: &HashMap<String, HashSet<String>>,
        layers: &[String],
    ) -> bool {
        // Self-dependency is always allowed
        if from_layer == imported_module {
            return false;
        }

        // Check if imported module is a known layer
        if !layers.contains(&imported_module.to_string()) {
            return false; // Not a layer, no violation
        }

        // Check if this dependency is allowed
        if let Some(allowed) = allowed_deps.get(from_layer) {
            !allowed.contains(imported_module)
        } else {
            // No rules defined for this layer, allow all
            false
        }
    }
}

impl Default for LayerDependencyAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Analyzer for LayerDependencyAnalyzer {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Layer Dependency Checker"
    }

    fn dimension(&self) -> Dimension {
        Dimension::Architecture
    }

    async fn is_available(&self) -> bool {
        true // Always available - uses built-in analysis
    }

    async fn analyze(&self, project_path: &Path, config: &Config) -> QcResult<AnalysisResult> {
        let start = Instant::now();

        let layers = &config.architecture.layers;
        let allowed_deps = &config.architecture.allowed_dependencies;

        // If no layers configured, skip analysis
        if layers.is_empty() {
            return Ok(AnalysisResult {
                analyzer_id: self.id.clone(),
                dimension: Dimension::Architecture,
                findings: Vec::new(),
                duration_ms: start.elapsed().as_millis() as u64,
                success: true,
                message: Some("No architecture layers configured".to_string()),
            });
        }

        // Build allowed dependencies map
        let mut allowed_map: HashMap<String, HashSet<String>> = HashMap::new();
        for dep in allowed_deps {
            allowed_map.insert(dep.from.clone(), dep.to.iter().cloned().collect());
        }

        let mut findings = Vec::new();

        // Walk through Rust source files
        let src_path = project_path.join("src");
        for entry in WalkDir::new(&src_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
        {
            let file_path = entry.path();

            // Determine which layer this file belongs to
            let Some(from_layer) = self.get_layer(file_path, layers) else {
                continue;
            };

            // Read and parse the file
            let Ok(content) = std::fs::read_to_string(file_path) else {
                continue;
            };

            let imports = self.extract_imports(&content);

            for imported in imports {
                if self.check_violation(&from_layer, &imported, &allowed_map, layers) {
                    let relative_path = file_path
                        .strip_prefix(project_path)
                        .unwrap_or(file_path)
                        .display()
                        .to_string();

                    findings.push(Finding {
                        id: format!("layer-deps/{}->{}", from_layer, imported),
                        message: format!(
                            "Layer '{}' should not depend on '{}' (not in allowed dependencies)",
                            from_layer, imported
                        ),
                        severity: Severity::Error,
                        dimension: Dimension::Architecture,
                        location: Some(Location {
                            file: relative_path,
                            line: None,
                            column: None,
                        }),
                        rule: Some("layer-dependency".to_string()),
                        suggestion: Some(
                            "Move shared code to a common layer or update architecture rules".to_string()
                        ),
                    });
                }
            }
        }

        debug!(violations = findings.len(), "layer dependency check complete");

        let duration_ms = start.elapsed().as_millis() as u64;

        Ok(AnalysisResult {
            analyzer_id: self.id.clone(),
            dimension: Dimension::Architecture,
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
    fn test_layer_deps_analyzer_id() {
        let analyzer = LayerDependencyAnalyzer::new();
        assert_eq!(analyzer.id(), "layer-deps");
        assert_eq!(analyzer.dimension(), Dimension::Architecture);
    }

    #[test]
    fn test_extract_imports() {
        let analyzer = LayerDependencyAnalyzer::new();
        let content = r#"
use crate::api::Analyzer;
use crate::spi::types::Finding;
use std::path::Path;
"#;
        let imports = analyzer.extract_imports(content);
        assert!(imports.contains(&"api".to_string()));
        assert!(imports.contains(&"spi".to_string()));
    }
}
