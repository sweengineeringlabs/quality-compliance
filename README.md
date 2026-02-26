# Quality Compliance (qc)

A unified, polyglot code quality enforcement tool that checks code against multiple quality dimensions.

## Features

- **Multi-dimensional analysis**: Style, security, architecture, documentation, testing, complexity, dependencies
- **Configurable policies**: Advisory, warning, or error enforcement per dimension
- **Scoring system**: 0-100 compliance score with configurable thresholds
- **Multiple output formats**: Text (colored), JSON, SARIF (planned)
- **Extensible**: Plugin architecture for custom analyzers

## Installation

```bash
cargo install --path .
```

## Quick Start

```bash
# Initialize configuration
qc init

# Run compliance check
qc check

# Generate JSON report
qc check --format json

# List available analyzers
qc analyzers
```

## Analyzers

### Enforcement Analyzers

Check for objective violations - findings are typically Warning or Error:

| Analyzer | Dimension | Description |
|----------|-----------|-------------|
| `rustfmt` | Style | Code formatting |
| `cargo-audit` | Security | Dependency vulnerabilities |
| `layer-deps` | Architecture | Module dependency rules |
| `test-coverage` | Testing | Coverage thresholds |
| `outdated-deps` | Dependencies | Outdated packages |

### Convention Analyzers

Check for best practices - findings are typically Advisory:

| Analyzer | Dimension | Description |
|----------|-----------|-------------|
| `idioms` | Style | Builder pattern, generics, params |
| `complexity` | Complexity | Function length, nesting |
| `doc-coverage` | Documentation | Missing docs |

## Configuration

Create `compliance.toml` in your project root:

```toml
[compliance]
version = "1"

[compliance.dimensions]
style = { enabled = true, policy = "warning" }
security = { enabled = true, policy = "error" }
architecture = { enabled = true, policy = "warning" }
complexity = { enabled = true, policy = "advisory" }

[compliance.thresholds]
min_score = 70
max_errors = 0
max_warnings = 50

[architecture]
layers = ["spi", "api", "core"]
allowed_dependencies = [
    { from = "api", to = ["core"] },
    { from = "core", to = ["spi"] },
]
```

## Scoring

- Start at 100 points
- -10 points per Error
- -2 points per Warning
- -0.5 points per Advisory

## Documentation

- [Vision](docs/0-ideation/vision.md)
- [Backlog](docs/0-ideation/backlog.md)
- [Requirements (SRS)](docs/1-requirement/srs.md)
- [Analyzers](docs/2-design/analyzers.md)

## License

MIT
