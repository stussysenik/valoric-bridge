mod ir;
mod connect;
mod detect;
mod generate;
mod pr;
mod store;
mod plugins;
mod scanners;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "valoric",
    version = "0.1.0",
    about = "Valoric Bridge — Design-to-code drift detection and auto-fix",
    long_about = "The always-on design-to-code agent. Watches Penpot designs, detects drift from your codebase, and auto-opens PRs with pixel-perfect fixes."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Connect to a Penpot instance
    Connect {
        /// Penpot instance URL
        url: String,
        /// Access token (or set PENPOT_TOKEN env var)
        #[arg(long)]
        token: Option<String>,
    },
    /// Scan codebase for design drift
    Scan {
        /// Penpot project ID
        #[arg(long)]
        project: String,
        /// Path to codebase
        #[arg(long, default_value = "./src")]
        codebase: PathBuf,
        /// Output report to file
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Generate fix files from drift report
    Fix {
        /// Path to drift report JSON
        #[arg(long)]
        report: PathBuf,
        /// Target framework (css, tailwind, typescript)
        #[arg(long, default_value = "css")]
        target: String,
        /// Output directory
        #[arg(long, default_value = "./valoric-fixes")]
        output: PathBuf,
    },
    /// Open a PR with generated fixes
    Pr {
        /// Path to drift report JSON
        #[arg(long)]
        report: PathBuf,
        /// Target repo (org/repo)
        #[arg(long)]
        repo: String,
        /// Directory containing fixes
        #[arg(long, default_value = "./valoric-fixes")]
        fixes_dir: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Connect { url, token } => {
            cmd_connect(&url, token).await?;
        }
        Commands::Scan { project, codebase, output } => {
            cmd_scan(&project, &codebase, output.as_ref()).await?;
        }
        Commands::Fix { report, target, output } => {
            cmd_fix(&report, &target, &output)?;
        }
        Commands::Pr { report, repo, fixes_dir } => {
            cmd_pr(&report, &repo, &fixes_dir)?;
        }
    }

    Ok(())
}

async fn cmd_connect(url: &str, token: Option<String>) -> Result<()> {
    let token = token
        .or_else(|| std::env::var("PENPOT_TOKEN").ok())
        .context("Provide --token or set PENPOT_TOKEN env var")?;

    println!("{} Validating connection to {}", "→".cyan(), url.bold());

    let client = connect::PenpotClient::new(url, &token);
    match client.validate().await {
        Ok(true) => {
            println!("{} Connected successfully!", "✓".green());

            let mut creds = store::CredentialStore::new()?.load()?;
            creds.penpot_url = Some(url.to_string());
            creds.penpot_token = Some(token);
            store::CredentialStore::new()?.save(&creds)?;

            println!("{} Credentials saved to ~/.valoric/credentials.enc", "✓".green());
        }
        Ok(false) => {
            println!("{} Authentication failed. Check your token.", "✗".red());
        }
        Err(e) => {
            println!("{} Connection error: {}", "✗".red(), e);
        }
    }

    Ok(())
}

async fn cmd_scan(project: &str, codebase: &PathBuf, output: Option<&PathBuf>) -> Result<()> {
    println!("{} Loading credentials...", "→".cyan());
    let creds = store::CredentialStore::new()?.load()?;
    let url = creds.penpot_url.context("Run `valoric connect` first")?;
    let token = creds.penpot_token.context("Run `valoric connect` first")?;

    println!("{} Fetching design tokens from Penpot...", "→".cyan());
    let client = connect::PenpotClient::new(&url, &token);
    let tokens = client.get_tokens(project).await?;

    println!("{} Found {} design tokens", "✓".cyan(), tokens.tokens.len());
    println!("{} Scanning codebase at {}...", "→".cyan(), codebase.display());

    let codebase_tokens = detect::scan_codebase(codebase)?;
    println!("{} Codebase scan complete", "✓".green());

    let report = detect::detect_drift(&tokens, &codebase_tokens, project, &codebase.display().to_string());
    detect::print_report(&report);

    if let Some(path) = output {
        let json = serde_json::to_string_pretty(&report)?;
        std::fs::write(path, json)?;
        println!("{} Report saved to {}", "✓".cyan(), path.display());
    }

    if !report.drift_items.is_empty() {
        std::process::exit(1);
    }

    Ok(())
}

fn cmd_fix(report_path: &PathBuf, target: &str, output: &PathBuf) -> Result<()> {
    println!("{} Loading drift report...", "→".cyan());
    let json = std::fs::read_to_string(report_path)?;
    let report: ir::drift::DriftReport = serde_json::from_str(&json)?;

    let registry = plugins::PluginRegistry::default();

    match target {
        "css" | "tailwind" | "typescript" => {
            let files = generate::generate_css_fixes(&report, output)?;
            println!("{} Generated {} fix file(s)", "✓".green(), files.len());
            for f in &files {
                println!("    {}", f.cyan());
            }
        }
        plugin_name => {
            if let Some(plugin) = registry.get(plugin_name) {
                let files = plugin.generate_fix(&report, output)?;
                println!("{} Generated {} fix file(s) via {} plugin", "✓".green(), files.len(), plugin.name());
                for f in &files {
                    println!("    {}", f.cyan());
                }
            } else {
                println!("{} Unknown target '{}'. Available: {}", "✗".red(), target, registry.list().join(", "));
            }
        }
    }

    Ok(())
}

fn cmd_pr(report_path: &PathBuf, repo: &str, fixes_dir: &str) -> Result<()> {
    println!("{} Loading drift report...", "→".cyan());
    let json = std::fs::read_to_string(report_path)?;
    let report: ir::drift::DriftReport = serde_json::from_str(&json)?;

    pr::create_pr(&report, repo, fixes_dir)?;

    Ok(())
}
