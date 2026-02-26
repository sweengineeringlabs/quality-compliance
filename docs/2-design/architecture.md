# Architecture

The Quality Compliance tool follows the **SEA (SPI-Extension-API)** architecture pattern, providing a clean separation of concerns and extensibility.

## SEA Pattern Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                         CONSUMERS                                │
│                    (CLI, CI/CD, IDE plugins)                     │
└─────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                            API                                   │
│                                                                  │
│  Public traits and interfaces for extensibility                  │
│  • Analyzer trait      - Quality checkers                        │
│  • Reporter trait      - Output formatters                       │
│  • ConfigProvider trait - Configuration sources                  │
└─────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                         EXTENSION                                │
│                                                                  │
│  Core implementation + Built-in extensions                       │
│  ┌─────────────────┐  ┌──────────────────┐                      │
│  │ Rust Analyzers  │  │ Polyglot Analyzers│                      │
│  │ (language-specific) │  │ (language-agnostic) │                      │
│  └─────────────────┘  └──────────────────┘                      │
│  • Engine         - Orchestrates analyzers                       │
│  • Config         - TOML configuration system                    │
│  • Reporters      - Text, JSON formatters                        │
└─────────────────────────────────────────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                            SPI                                   │
│                                                                  │
│  Service Provider Interface - Internal contracts                 │
│  • Types      - Dimension, Severity, Finding, etc.              │
│  • Errors     - QcError, QcResult                               │
│  • Data       - AnalysisResult, ComplianceReport                │
└─────────────────────────────────────────────────────────────────┘
```

## Analyzer Architecture

The `Analyzer` trait (SPI) defines the contract for all analyzers. Implementations fall into two categories:

```
┌─────────────────────────────────────────────────────────────────┐
│                     Analyzer (trait - SPI)                       │
│                                                                  │
│  fn id() -> &str                                                │
│  fn name() -> &str                                              │
│  fn dimension() -> Dimension                                    │
│  async fn is_available() -> bool                                │
│  async fn analyze(path, config) -> QcResult<AnalysisResult>     │
└─────────────────────────────────────────────────────────────────┘
                    ▲                           ▲
                    │                           │
    ┌───────────────┴───────────────┐    ┌─────┴─────────────────┐
    │      Rust Analyzers           │    │  Polyglot Analyzers   │
    │   (Language-Specific)         │    │  (Language-Agnostic)  │
    │                               │    │                       │
    │  Wrap Rust toolchain:         │    │  Built-in analysis:   │
    │  • ClippyAnalyzer             │    │  • ComplexityAnalyzer │
    │  • RustfmtAnalyzer            │    │  • DocCoverageAnalyzer│
    │  • CargoAuditAnalyzer         │    │                       │
    │  • IdiomsAnalyzer             │    │  Supports:            │
    │                               │    │  Rust, Python, Go,    │
    │  Detection: AST-based (high)  │    │  TypeScript, JS, Java │
    │  Requires: cargo, rustfmt,    │    │  C#, C, C++           │
    │            clippy, cargo-audit│    │                       │
    └───────────────────────────────┘    │  Detection: Text-based│
                                         │  Requires: Nothing    │
                                         └───────────────────────┘
```

### Why Two Categories?

| Aspect | Rust Analyzers | Polyglot Analyzers |
|--------|----------------|-------------------|
| **Scope** | Rust only | Any language |
| **Detection** | AST-based (via tools) | Text/pattern-based |
| **Accuracy** | High | Medium |
| **Dependencies** | External tools required | None (built-in) |
| **Use case** | Rust projects | Multi-language projects |

### Analyzer Selection Strategy

```
Is it a Rust project?
├── Yes → Use Rust Analyzers (clippy covers most checks)
│         Polyglot analyzers are redundant
│
└── No  → Use Polyglot Analyzers
          (Python, Go, TypeScript, etc.)
```

## Layer Responsibilities

### SPI Layer (`src/spi/`)

The **Service Provider Interface** defines internal contracts and data types. This is the foundation that all other layers build upon.

```
src/spi/
├── mod.rs      # Module exports
├── types.rs    # Core types: Dimension, Severity, Finding, etc.
└── error.rs    # Error types: QcError, QcResult
```

**Key Types:**

| Type | Purpose |
|------|---------|
| `Dimension` | Quality categories (Style, Security, Architecture, etc.) |
| `Severity` | Finding severity (Advisory, Warning, Error) |
| `Policy` | Enforcement level per dimension |
| `Finding` | Single compliance issue with location and metadata |
| `AnalysisResult` | Output from one analyzer |
| `ComplianceReport` | Aggregated report with score |
| `QcError` | Error types for the system |

**Design Principles:**
- No dependencies on other layers
- Pure data types with serialization support
- Stable contracts that rarely change

### API Layer (`src/api/`)

The **API** layer defines public traits for extensibility. External consumers implement these to extend the system.

```
src/api/
├── mod.rs      # Module exports
└── traits.rs   # Analyzer, Reporter, ConfigProvider traits
```

**Key Traits:**

```rust
/// Quality analyzer - checks code against rules (SPI contract)
#[async_trait]
pub trait Analyzer: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn dimension(&self) -> Dimension;
    async fn is_available(&self) -> bool;
    async fn analyze(&self, path: &Path, config: &Config) -> QcResult<AnalysisResult>;
}

/// Report formatter - converts reports to output formats
pub trait Reporter: Send + Sync {
    fn format(&self) -> OutputFormat;
    fn render(&self, report: &ComplianceReport) -> QcResult<String>;
}

/// Configuration source - loads config from various sources
#[async_trait]
pub trait ConfigProvider: Send + Sync {
    async fn load(&self) -> QcResult<Config>;
    fn is_available(&self) -> bool;
    fn priority(&self) -> u8;
}
```

**Design Principles:**
- Depends only on SPI
- Defines contracts, not implementations
- Async-ready for I/O operations

### Extension Layer (`src/core/` + `src/analyzers/`)

The **Extension** layer contains the core implementation and built-in extensions.

```
src/core/
├── mod.rs              # Module exports
├── config.rs           # TOML configuration system
├── engine.rs           # Analysis orchestration
└── reporters/
    ├── mod.rs
    ├── text.rs         # Terminal output with colors
    └── json.rs         # JSON output for CI/CD

src/analyzers/
├── mod.rs              # Registry + factory functions
│
├── rust/               # Rust-specific analyzers
│   ├── mod.rs
│   ├── clippy.rs       # cargo clippy (700+ lints)
│   ├── rustfmt.rs      # cargo fmt
│   ├── cargo_audit.rs  # Dependency vulnerabilities
│   └── idioms.rs       # Rust patterns (builder, generics)
│
├── polyglot/           # Language-agnostic analyzers
│   ├── mod.rs
│   ├── language.rs     # Language detection from extensions
│   ├── complexity.rs   # Function length, nesting, params
│   └── documentation.rs # Missing docs
│
├── architecture/
│   └── layer_deps.rs   # Module dependency rules
│
├── dependencies/
│   └── outdated.rs     # cargo outdated
│
└── testing/
    └── coverage.rs     # cargo tarpaulin
```

**Key Components:**

| Component | Purpose |
|-----------|---------|
| `Engine` | Orchestrates analyzers, builds reports, calculates scores |
| `Config` | Loads/parses TOML, provides defaults, finds config files |
| `TextReporter` | Colored terminal output |
| `JsonReporter` | Machine-readable JSON output |

**Factory Functions:**

```rust
/// All built-in analyzers
pub fn builtin_analyzers() -> Vec<Arc<dyn Analyzer>>

/// Rust-specific analyzers only
pub fn rust_analyzers() -> Vec<Arc<dyn Analyzer>>

/// Polyglot (language-agnostic) analyzers only
pub fn polyglot_analyzers() -> Vec<Arc<dyn Analyzer>>
```

## Polyglot Language Support

The `Language` enum in `polyglot/language.rs` provides language detection and syntax information:

```rust
pub enum Language {
    Rust,
    Python,
    Go,
    TypeScript,
    JavaScript,
    Java,
    CSharp,
    Cpp,
    C,
    Unknown,
}

impl Language {
    /// Detect from file extension
    pub fn from_path(path: &Path) -> Self;

    /// Get comment syntax for this language
    pub fn comment_syntax(&self) -> CommentSyntax;

    /// Get function declaration patterns
    pub fn function_patterns(&self) -> &[&str];

    /// Get struct/class patterns
    pub fn struct_patterns(&self) -> &[&str];
}
```

**Supported File Extensions:**

| Language | Extensions |
|----------|------------|
| Rust | `.rs` |
| Python | `.py` |
| Go | `.go` |
| TypeScript | `.ts`, `.tsx` |
| JavaScript | `.js`, `.jsx`, `.mjs` |
| Java | `.java` |
| C# | `.cs` |
| C++ | `.cpp`, `.cc`, `.cxx`, `.hpp` |
| C | `.c`, `.h` |

## Data Flow

```
┌──────────┐     ┌────────┐     ┌────────┐     ┌──────────┐
│  Config  │────▶│ Engine │────▶│Analyzer│────▶│ Finding  │
│  (TOML)  │     │        │     │   1    │     │   [ ]    │
└──────────┘     │        │     └────────┘     └──────────┘
                 │        │     ┌────────┐     ┌──────────┐
                 │        │────▶│Analyzer│────▶│ Finding  │
                 │        │     │   2    │     │   [ ]    │
                 │        │     └────────┘     └──────────┘
                 │        │     ┌────────┐     ┌──────────┐
                 │        │────▶│Analyzer│────▶│ Finding  │
                 │        │     │   N    │     │   [ ]    │
                 └────────┘     └────────┘     └──────────┘
                      │
                      ▼
                 ┌────────┐     ┌──────────┐     ┌────────┐
                 │ Build  │────▶│ Report   │────▶│Reporter│
                 │ Report │     │ (scored) │     │        │
                 └────────┘     └──────────┘     └────────┘
                                                      │
                                                      ▼
                                                 ┌────────┐
                                                 │ Output │
                                                 │(text/  │
                                                 │ json)  │
                                                 └────────┘
```

### Analysis Flow

1. **Load Configuration**
   - Find `compliance.toml` in project or parents
   - Parse and validate configuration
   - Apply defaults for missing values

2. **Initialize Engine**
   - Create `Engine` instance
   - Register analyzers via factory function

3. **Run Analysis**
   - For each registered analyzer:
     - Check if dimension is enabled in config
     - Check if analyzer is available (tools installed)
     - Execute `analyze()` on project path
     - Collect `AnalysisResult` with findings

4. **Build Report**
   - Aggregate all findings
   - Count by severity and dimension
   - Calculate compliance score

5. **Check Thresholds**
   - Compare against `min_score`, `max_errors`, `max_warnings`
   - Return pass/fail status

6. **Render Output**
   - Select reporter based on format (text/json)
   - Render `ComplianceReport` to string

## Module Dependencies

```
                    ┌─────┐
                    │ CLI │  (src/main.rs)
                    └──┬──┘
                       │
         ┌─────────────┼─────────────┐
         │             │             │
         ▼             ▼             ▼
    ┌────────┐   ┌──────────┐   ┌───────────────────────┐
    │  API   │   │   Core   │   │      Analyzers        │
    │        │   │          │   │                       │
    │Analyzer│◀──│  Engine  │──▶│ ┌─────────┐ ┌───────┐ │
    │Reporter│◀──│  Config  │   │ │  Rust   │ │Polyglot│ │
    │        │   │Reporters │   │ │ clippy  │ │complex │ │
    └────┬───┘   └────┬─────┘   │ │ rustfmt │ │docs    │ │
         │            │         │ └─────────┘ └───────┘ │
         │            │         └───────────────────────┘
         │            │                   │
         └────────────┼───────────────────┘
                      │
                      ▼
                  ┌───────┐
                  │  SPI  │
                  │       │
                  │ Types │
                  │Errors │
                  └───────┘
```

**Dependency Rules:**
- SPI has no internal dependencies
- API depends only on SPI
- Core depends on SPI and API
- Analyzers depend on SPI, API, and Core (for Config)
- CLI depends on all layers

## Extension Points

### Adding a Rust-Specific Analyzer

1. Create module under `src/analyzers/rust/`
2. Implement the `Analyzer` trait
3. Register in `rust_analyzers()` and `builtin_analyzers()`

```rust
// src/analyzers/rust/my_analyzer.rs
pub struct MyRustAnalyzer { id: String }

#[async_trait]
impl Analyzer for MyRustAnalyzer {
    fn id(&self) -> &str { &self.id }
    fn name(&self) -> &str { "My Rust Analyzer" }
    fn dimension(&self) -> Dimension { Dimension::Style }

    async fn is_available(&self) -> bool {
        // Check if required tool is installed
        Command::new("my-tool").arg("--version").output().await.is_ok()
    }

    async fn analyze(&self, path: &Path, config: &Config) -> QcResult<AnalysisResult> {
        // Run tool and parse output
    }
}
```

### Adding a Polyglot Analyzer

1. Create module under `src/analyzers/polyglot/`
2. Use `Language::from_path()` for language detection
3. Implement language-specific logic using `Language` methods

```rust
// src/analyzers/polyglot/my_analyzer.rs
pub struct MyPolyglotAnalyzer { id: String }

#[async_trait]
impl Analyzer for MyPolyglotAnalyzer {
    async fn analyze(&self, path: &Path, config: &Config) -> QcResult<AnalysisResult> {
        for file in WalkDir::new(path) {
            let lang = Language::from_path(file.path());
            if lang == Language::Unknown { continue; }

            // Use lang.function_patterns(), lang.comment_syntax(), etc.
        }
    }
}
```

### Adding a New Language

1. Add variant to `Language` enum
2. Implement detection in `from_path()`
3. Add syntax info in `comment_syntax()`, `function_patterns()`, etc.

```rust
// In polyglot/language.rs
pub enum Language {
    // ... existing
    Ruby,  // Add new language
}

impl Language {
    pub fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|e| e.to_str()) {
            Some("rb") => Language::Ruby,
            // ...
        }
    }
}
```

### Adding a New Reporter

1. Create module under `src/core/reporters/`
2. Implement the `Reporter` trait
3. Add to reporter selection logic in CLI

```rust
pub struct SarifReporter;

impl Reporter for SarifReporter {
    fn format(&self) -> OutputFormat { OutputFormat::Sarif }

    fn render(&self, report: &ComplianceReport) -> QcResult<String> {
        // Convert to SARIF format
    }
}
```

### Adding a New Dimension

1. Add variant to `Dimension` enum in SPI
2. Add config section in `Config` struct
3. Update `is_dimension_enabled()` and `dimension_policy()`
4. Create analyzer(s) for the dimension

## Concurrency Model

- Analyzers run **sequentially** (current implementation)
- Engine is designed for future **parallel execution**:
  - `Analyzer` trait is `Send + Sync`
  - `analyze()` is async
  - `Arc<dyn Analyzer>` enables shared ownership

Future parallel execution:

```rust
// Potential future implementation
let handles: Vec<_> = analyzers
    .iter()
    .map(|a| tokio::spawn(a.analyze(path, config)))
    .collect();

let results = futures::future::join_all(handles).await;
```

## Configuration Hierarchy

```
┌─────────────────────────────────────┐
│         Default Values              │  (compiled into binary)
└─────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│      Project compliance.toml        │  (project root)
└─────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│     Parent directory configs        │  (walked up)
└─────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│       CLI arguments/flags           │  (highest priority)
└─────────────────────────────────────┘
```

## Error Handling

```rust
pub enum QcError {
    ConfigNotFound { path },     // Configuration issues
    ConfigParse { message },
    ConfigInvalid { message },

    AnalyzerFailed { analyzer, message },  // Analyzer issues
    AnalyzerNotFound { name },
    ToolNotFound { tool, analyzer },

    Io(std::io::Error),         // External errors
    Json(serde_json::Error),
    Toml(toml::de::Error),

    Internal(String),           // Catch-all
}
```

**Error Philosophy:**
- Analyzers should not panic
- Missing tools → skip analyzer, report warning
- Parse failures → return descriptive error
- I/O errors → wrap and propagate
