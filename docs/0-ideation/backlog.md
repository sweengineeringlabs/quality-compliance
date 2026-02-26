# Product Backlog

## Integration Points

| ID | Feature | Description | Complexity |
|----|---------|-------------|------------|
| INT-01 | CLI Tool | Primary interface, runs locally | M |
| INT-02 | GitHub Actions | Native action for CI/CD | M |
| INT-03 | GitLab CI | Template/include for GitLab | M |
| INT-04 | Jenkins | Plugin or shell integration | L |
| INT-05 | Azure DevOps | Task extension | M |
| INT-06 | Pre-commit Hooks | Via pre-commit framework | S |
| INT-07 | VS Code Extension | Real-time feedback in editor | L |
| INT-08 | JetBrains Plugin | IntelliJ/CLion integration | L |
| INT-09 | Neovim/LSP | LSP server for findings | M |
| INT-10 | API Server | REST API for external tools | M |

## Quality Dimensions

| ID | Dimension | Description | Rust Tools | Priority |
|----|-----------|-------------|------------|----------|
| DIM-01 | Style | Formatting, naming, conventions | rustfmt, clippy | P0 |
| DIM-02 | Security | Vulnerabilities, secrets, unsafe | cargo-audit, cargo-deny | P0 |
| DIM-03 | Architecture | Layer violations, dependencies | custom, cargo-modules | P1 |
| DIM-04 | Documentation | API docs, README, changelog | rustdoc, custom | P1 |
| DIM-05 | Testing | Coverage, test quality | tarpaulin, cargo-nextest | P1 |
| DIM-06 | Complexity | Cyclomatic, cognitive | clippy, custom | P2 |
| DIM-07 | Dependencies | Licenses, outdated, duplicates | cargo-deny, cargo-outdated | P2 |
| DIM-08 | Performance | Known anti-patterns | clippy, custom | P3 |

## Language Support

| ID | Language | Priority | Notes |
|----|----------|----------|-------|
| LANG-01 | Rust | P0 | MVP |
| LANG-02 | Go | P1 | golangci-lint, gosec |
| LANG-03 | TypeScript/JS | P1 | ESLint, npm audit |
| LANG-04 | Python | P1 | ruff, bandit, black |
| LANG-05 | Java/Kotlin | P2 | Checkstyle, SpotBugs |
| LANG-06 | C/C++ | P3 | clang-tidy, cppcheck |

## Core Features

| ID | Feature | Description | Priority |
|----|---------|-------------|----------|
| CORE-01 | Config Inheritance | Extend org profiles | P0 |
| CORE-02 | Policy Modes | advisory/warning/error | P0 |
| CORE-03 | JSON Output | Machine-readable findings | P0 |
| CORE-04 | SARIF Output | IDE-compatible format | P1 |
| CORE-05 | HTML Reports | Shareable web reports | P2 |
| CORE-06 | Auto-fix | Apply fixes automatically | P2 |
| CORE-07 | Incremental | Only check changed files | P1 |
| CORE-08 | Caching | Speed up repeated runs | P1 |
| CORE-09 | Parallel | Multi-threaded analysis | P1 |
| CORE-10 | Custom Rules | DSL for user-defined rules | P3 |
| CORE-11 | Baseline | Ignore pre-existing issues | P2 |
| CORE-12 | Trend Tracking | Historical compliance data | P2 |

## Compliance Profiles (Presets)

| ID | Profile | Description | Priority |
|----|---------|-------------|----------|
| PROF-01 | default | Sensible defaults | P0 |
| PROF-02 | strict | Maximum checks, zero tolerance | P1 |
| PROF-03 | security-focused | OWASP, SANS coverage | P1 |
| PROF-04 | soc2 | SOC2 compliance rules | P2 |
| PROF-05 | hipaa | Healthcare data rules | P3 |
| PROF-06 | pci-dss | Payment card security | P3 |

## User Stories

### Developer Workflow
- [ ] As a developer, I want to run quality checks before committing
- [ ] As a developer, I want to see exactly what's wrong and how to fix it
- [ ] As a developer, I want checks to run fast (< 5s incremental)
- [ ] As a developer, I want auto-fix for common issues

### Tech Lead Workflow
- [ ] As a tech lead, I want to define team-specific standards
- [ ] As a tech lead, I want to enforce standards in CI
- [ ] As a tech lead, I want to see compliance trends over time
- [ ] As a tech lead, I want to allow exceptions with justification

### Platform Team Workflow
- [ ] As a platform engineer, I want org-wide policy inheritance
- [ ] As a platform engineer, I want to audit compliance across repos
- [ ] As a platform engineer, I want to integrate with existing CI

### Security Team Workflow
- [ ] As a security engineer, I want vulnerability scanning in CI
- [ ] As a security engineer, I want secrets detection
- [ ] As a security engineer, I want audit logs of findings
- [ ] As a security engineer, I want alerts on critical issues

## Technical Debt / Improvements

| ID | Item | Notes |
|----|------|-------|
| TECH-01 | Plugin architecture | Dynamic loading vs compiled-in |
| TECH-02 | Language detection | Auto-detect project languages |
| TECH-03 | Monorepo support | Per-package configs |
| TECH-04 | Remote config | Fetch org config from URL |
| TECH-05 | Suppressions | Inline comment suppressions |
