# Analyzers

The quality compliance tool includes built-in analyzers that check code across multiple dimensions. Analyzers are organized by language scope and enforcement nature.

## Analyzer Organization

### By Language Scope

```
┌─────────────────────────────────────────────────────────────┐
│                    Analyzer (trait - SPI)                    │
└─────────────────────────────────────────────────────────────┘
                    ▲                           ▲
                    │                           │
    ┌───────────────┴───────────────┐    ┌─────┴─────────────┐
    │      Rust Analyzers           │    │ Polyglot Analyzers│
    │   (Language-Specific)         │    │ (Language-Agnostic)│
    ├───────────────────────────────┤    ├───────────────────┤
    │ • clippy      (style/all)     │    │ • complexity      │
    │ • rustfmt     (style)         │    │ • doc-coverage    │
    │ • cargo-audit (security)      │    │                   │
    │ • idioms      (style)         │    │ Supports:         │
    │                               │    │ Rust, Python, Go, │
    │ Detection: AST-based (high)   │    │ TS, JS, Java, C#  │
    │ Requires: Rust toolchain      │    │ C, C++            │
    └───────────────────────────────┘    └───────────────────┘
```

### Rust-Specific Analyzers

Wrap Rust toolchain for high-accuracy analysis:

| Analyzer | Dimension | Tool | What it checks |
|----------|-----------|------|----------------|
| `clippy` | Style | cargo-clippy | 700+ lints (style, correctness, perf) |
| `rustfmt` | Style | rustfmt | Code formatting |
| `cargo-audit` | Security | cargo-audit | Dependency vulnerabilities |
| `idioms` | Style | (built-in) | Builder pattern, generics |

### Polyglot Analyzers

Work across multiple languages using text-based analysis:

| Analyzer | Dimension | Languages | What it checks |
|----------|-----------|-----------|----------------|
| `complexity` | Complexity | All | Function length, nesting, params |
| `doc-coverage` | Documentation | All | Missing documentation |

### Other Analyzers

| Analyzer | Dimension | What it checks |
|----------|-----------|----------------|
| `layer-deps` | Architecture | Module dependency rules |
| `outdated-deps` | Dependencies | Outdated packages |
| `test-coverage` | Testing | Code coverage % |

## Analyzer Categories (by Nature)

### Enforcement Analyzers

These check for **objective violations** with clear right/wrong answers. Findings are typically Warning or Error severity.

| Analyzer | Type | What it enforces |
|----------|------|------------------|
| `clippy` | Rust | Correctness, style, performance |
| `rustfmt` | Rust | Code formatting standards |
| `cargo-audit` | Rust | No known vulnerabilities |
| `layer-deps` | Any | Module dependency rules |
| `test-coverage` | Rust | Minimum coverage thresholds |
| `outdated-deps` | Rust | Up-to-date packages |

### Convention Analyzers

These check for **idiomatic patterns and best practices** - guidance rather than rules. Findings are typically Advisory severity.

| Analyzer | Type | What it suggests |
|----------|------|------------------|
| `idioms` | Rust | Builder pattern, specific over generic |
| `complexity` | Polyglot | Function length, nesting depth |
| `doc-coverage` | Polyglot | Missing documentation |

## Policy Levels

Each dimension can be configured with a policy that determines how findings affect the compliance check:

| Policy | Behavior | Exit Code |
|--------|----------|-----------|
| `advisory` | Report findings, informational only | 0 (pass) |
| `warning` | Report as warnings, affects score | 0 (pass) |
| `error` | Fail the compliance check | 1 (fail) |

## Idioms Analyzer

### What are Idioms?

An "idiom" is a conventional, natural way of writing code in a language. The idioms analyzer checks whether code follows **Rust community conventions** and **design patterns**.

Unlike enforcement analyzers which check for objective violations, the idioms analyzer provides **guidance** that teams can adopt based on their preferences.

### Checks Performed

| Check | Rule ID | Severity | Threshold |
|-------|---------|----------|-----------|
| Too many generic type params | `specific-over-generic` | Advisory | >3 |
| Too many function params | `parameter-object` | Warning | >5 |
| Missing builder pattern | `builder-pattern` | Advisory | >5 fields |
| Complex impl blocks | `specific-over-generic` | Advisory | >3 generics |
| Complex where clauses | `specific-over-generic` | Advisory | >4 constraints |

### Rationale

#### Specific over Generic

Excessive generics increase cognitive load and compile times. Prefer concrete types when the abstraction isn't needed:

```rust
// Too generic - hard to understand, slow to compile
fn process<A, B, C, D, E>(a: A, b: B, c: C, d: D, e: E) -> Result<(), Error>

// Specific - clear intent, fast compilation
fn process(config: &Config, items: &[Item]) -> Result<(), Error>
```

#### Builder Pattern

Structs with many fields benefit from the builder pattern for clarity:

```rust
// Hard to read - what does each field mean?
let config = Config { a: 1, b: 2, c: 3, d: 4, e: 5, f: 6 };

// Clear - self-documenting field names
let config = Config::builder()
    .max_connections(100)
    .timeout_secs(30)
    .build()?;
```

#### Parameter Objects

Functions with many parameters should group related params into structs:

```rust
// Too many params - hard to call correctly
fn connect(host: &str, port: u16, user: &str, pass: &str, timeout: u64, retries: u8)

// Grouped - clear and extensible
fn connect(config: &ConnectionConfig)
```

## Complexity Analyzer

Checks code metrics that indicate maintainability issues:

| Check | Threshold | Severity |
|-------|-----------|----------|
| Function length | >50 lines | Warning |
| File length | >500 lines | Warning |
| Nesting depth | >4 levels | Advisory |
| Parameter count | >5 params | Warning |

## Architecture Analyzer (layer-deps)

Enforces module dependency rules defined in `compliance.toml`:

```toml
[architecture]
layers = ["spi", "api", "core", "analyzers"]
allowed_dependencies = [
    { from = "api", to = ["spi", "core"] },
    { from = "core", to = ["spi", "api"] },
    { from = "analyzers", to = ["spi", "api", "core"] },
]
```

Violations (e.g., `api` importing from `analyzers`) are reported as Errors.

## External Tool Requirements

Some analyzers require external tools to be installed:

| Analyzer | Required Tool | Install Command |
|----------|---------------|-----------------|
| `cargo-audit` | cargo-audit | `cargo install cargo-audit` |
| `outdated-deps` | cargo-outdated | `cargo install cargo-outdated` |
| `test-coverage` | cargo-tarpaulin | `cargo install cargo-tarpaulin` (Linux only) |

If a required tool is not installed, the analyzer is skipped with a warning.
