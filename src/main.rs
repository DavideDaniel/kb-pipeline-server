mod config;
mod db;
mod domain;
mod mcp;
mod tools;

use clap::{Parser, Subcommand};
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::mcp::McpServer;

#[derive(Parser)]
#[command(name = "kb-pipeline-server")]
#[command(author, version, about = "MCP server for managing a knowledge base curation pipeline")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to configuration file
    #[arg(short, long)]
    config: Option<String>,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the MCP server (default)
    Serve,

    /// Initialize configuration and storage directories
    Init,

    /// Show current configuration
    ShowConfig,

    /// Print default configuration
    DefaultConfig,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    let log_level = if cli.debug { "debug" } else { "info" };
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(log_level));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    // Load configuration
    let config = if let Some(config_path) = &cli.config {
        let content = std::fs::read_to_string(config_path)?;
        toml::from_str(&content)?
    } else {
        Config::load()?
    };

    match cli.command.unwrap_or(Commands::Serve) {
        Commands::Serve => {
            let mut server = McpServer::new(config)?;
            server.run()?;
        }
        Commands::Init => {
            info!("Initializing KB Pipeline...");

            // Create config directory and default config
            config.save()?;
            info!("Created config at {:?}", Config::config_path());

            // Create storage directories
            config.init_storage()?;
            info!("Created storage at {:?}", config.storage_path);

            println!("KB Pipeline initialized successfully!");
            println!("Config: {:?}", Config::config_path());
            println!("Storage: {:?}", config.storage_path);
        }
        Commands::ShowConfig => {
            println!("{}", toml::to_string_pretty(&config)?);
        }
        Commands::DefaultConfig => {
            println!("{}", Config::default_toml());
        }
    }

    Ok(())
}
