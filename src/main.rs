//! Quality Compliance CLI
//!
//! Main entry point for the `qc` command-line tool.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use colored::Colorize;
use tracing_subscriber::EnvFilter;

use qc_lib::{analyzers, Config, Engine, JsonReporter, TextReporter};
use qc_lib::api::Reporter;

#[derive(Parser)]
#[command(name = "qc")]
#[command(author, version, about = "Code Quality Compliance Tool", long_about = None)]
struct Cli {
    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Disable colored output
    #[arg(long, global = true)]
    no_color: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run compliance check on the project
    Check {
        /// Path to the project (defaults to current directory)
        #[arg(short, long, default_value = ".")]
        path: PathBuf,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Fail if score is below threshold
        #[arg(long)]
        strict: bool,
    },

    /// Initialize a new compliance.toml configuration
    Init {
        /// Path to create the configuration
        #[arg(short, long, default_value = ".")]
        path: PathBuf,

        /// Overwrite existing configuration
        #[arg(long)]
        force: bool,
    },

    /// Generate a compliance report
    Report {
        /// Path to the project
        #[arg(short, long, default_value = ".")]
        path: PathBuf,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// List available analyzers
    Analyzers,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    // Initialize logging
    let filter = if cli.verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    match run(cli).await {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{}: {}", "Error".red().bold(), e);
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cli.command {
        Commands::Check { path, format, strict } => {
            cmd_check(&path, &format, strict, !cli.no_color).await
        }
        Commands::Init { path, force } => {
            cmd_init(&path, force)
        }
        Commands::Report { path, format, output } => {
            cmd_report(&path, &format, output.as_deref(), !cli.no_color).await
        }
        Commands::Analyzers => {
            cmd_analyzers(!cli.no_color)
        }
    }
}

async fn cmd_check(
    path: &Path,
    format: &str,
    strict: bool,
    use_colors: bool,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    // Canonicalize path
    let project_path = path.canonicalize()?;

    // Load configuration
    let config = Config::find_and_load(&project_path)?;

    // Create engine and register analyzers
    let mut engine = Engine::new();
    engine.register_all(analyzers::builtin_analyzers());

    // Run analysis
    let report = engine.analyze(&project_path, &config).await?;

    // Format output
    let output = match format {
        "json" => {
            let reporter = JsonReporter::new(true);
            reporter.render(&report)?
        }
        _ => {
            let reporter = TextReporter::new(use_colors);
            reporter.render(&report)?
        }
    };

    println!("{}", output);

    // Check thresholds if strict mode
    if strict {
        let status = engine.check_thresholds(&report, &config);
        if !status.is_passed() {
            return Ok(ExitCode::FAILURE);
        }
    }

    Ok(ExitCode::SUCCESS)
}

fn cmd_init(path: &Path, force: bool) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let config_path = path.join("compliance.toml");

    if config_path.exists() && !force {
        eprintln!(
            "{}: {} already exists. Use --force to overwrite.",
            "Error".red().bold(),
            config_path.display()
        );
        return Ok(ExitCode::FAILURE);
    }

    let default_config = Config::default_toml();
    std::fs::write(&config_path, default_config)?;

    println!(
        "{} Created {}",
        "Success:".green().bold(),
        config_path.display()
    );

    Ok(ExitCode::SUCCESS)
}

async fn cmd_report(
    path: &Path,
    format: &str,
    output: Option<&Path>,
    use_colors: bool,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    // Canonicalize path
    let project_path = path.canonicalize()?;

    // Load configuration
    let config = Config::find_and_load(&project_path)?;

    // Create engine and register analyzers
    let mut engine = Engine::new();
    engine.register_all(analyzers::builtin_analyzers());

    // Run analysis
    let report = engine.analyze(&project_path, &config).await?;

    // Format output
    let rendered = match format {
        "json" => {
            let reporter = JsonReporter::new(true);
            reporter.render(&report)?
        }
        _ => {
            let reporter = TextReporter::new(use_colors);
            reporter.render(&report)?
        }
    };

    // Write output
    if let Some(output_path) = output {
        std::fs::write(output_path, &rendered)?;
        println!(
            "{} Report written to {}",
            "Success:".green().bold(),
            output_path.display()
        );
    } else {
        println!("{}", rendered);
    }

    Ok(ExitCode::SUCCESS)
}

fn cmd_analyzers(use_colors: bool) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let analyzers = analyzers::builtin_analyzers();

    println!();
    if use_colors {
        println!("{}", "Available Analyzers".bold());
    } else {
        println!("Available Analyzers");
    }
    println!("{}", "=".repeat(50));

    for analyzer in &analyzers {
        let id = analyzer.id();
        let name = analyzer.name();
        let dimension = analyzer.dimension();

        if use_colors {
            println!("  {} - {} [{}]", id.cyan(), name, format!("{}", dimension).yellow());
        } else {
            println!("  {} - {} [{}]", id, name, dimension);
        }
    }

    println!();
    Ok(ExitCode::SUCCESS)
}
