use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use tracing_subscriber::{fmt, EnvFilter};

mod api_client;
mod auth;
mod catalog;
mod commands;
mod releases;

use api_client::ApiClient;
use auth::TokenStore;

#[derive(Debug, Parser)]
#[command(
    name = "marvel-cli",
    version,
    about = "CLI tool for syncing characters from SuperheroAPI via the Marvel API"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(
        long,
        global = true,
        default_value = "http://localhost:8080",
        help = "Base URL of the Marvel API server"
    )]
    api_url: String,

    #[arg(
        long,
        global = true,
        default_value = "info",
        help = "Log level (error, warn, info, debug, trace)"
    )]
    log_level: String,

    #[arg(
        long,
        global = true,
        default_value = "marvel_characters.json",
        help = "Path to the character catalog JSON file"
    )]
    catalog: PathBuf,
}

#[derive(Debug, Subcommand)]
enum Commands {
    #[command(about = "Login to the Marvel API and store your access token")]
    Login {
        #[arg(short, long, help = "Email address")]
        email: String,

        #[arg(short, long, help = "Password")]
        password: String,
    },

    #[command(about = "Logout and clear stored tokens")]
    Logout,

    #[command(about = "Show the currently authenticated user")]
    Whoami,

    #[command(about = "Sync a single character from SuperheroAPI by its API ID")]
    Sync {
        #[arg(short, long, help = "SuperheroAPI character ID (e.g., 1)")]
        id: String,

        #[arg(long, help = "Do not look up or tag releases for this character")]
        skip_releases: bool,
    },

    #[command(about = "Search SuperheroAPI and sync all matching characters")]
    Search {
        #[arg(short, long, help = "Search query (character name)")]
        query: String,

        #[arg(long, help = "Do not look up or tag releases for these characters")]
        skip_releases: bool,
    },

    #[command(about = "Sync all characters from the catalog into the local database")]
    SyncAll {
        #[arg(
            short,
            long,
            default_value_t = 0,
            help = "Maximum number of characters to sync (0 = all)"
        )]
        limit: usize,

        #[arg(
            long,
            default_value_t = 1,
            help = "Seconds to wait between sync requests"
        )]
        delay_seconds: u64,

        #[arg(long, help = "Do not look up or tag releases for these characters")]
        skip_releases: bool,
    },

    #[command(about = "Release calendar: list, sync and inspect movie and comic releases")]
    Releases {
        #[command(subcommand)]
        command: releases::ReleaseCommands,
    },

    #[command(about = "List synced characters from the local database")]
    List {
        #[arg(short, long, default_value_t = 1, help = "Page number")]
        page: u64,

        #[arg(short, long, default_value_t = 20, help = "Items per page")]
        limit: u64,

        #[arg(long, help = "Search by alias or real name")]
        search: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&cli.log_level)),
        )
        .init();

    let token_store = Arc::new(TokenStore::new()?);
    let api_client = Arc::new(ApiClient::new(&cli.api_url));

    let result = match &cli.command {
        Commands::Login { email, password } => {
            commands::login(&api_client, &token_store, email, password).await
        }
        Commands::Logout => commands::logout(&api_client, &token_store).await,
        Commands::Whoami => commands::whoami(&api_client, &token_store).await,
        Commands::Sync { id, skip_releases } => {
            commands::sync_character(&api_client, &token_store, id, *skip_releases).await
        }
        Commands::Search {
            query,
            skip_releases,
        } => commands::search_and_sync(&api_client, &token_store, query, *skip_releases).await,
        Commands::SyncAll {
            limit,
            delay_seconds,
            skip_releases,
        } => {
            commands::sync_all_from_catalog(
                &api_client,
                &token_store,
                &cli.catalog,
                *limit,
                *delay_seconds,
                *skip_releases,
            )
            .await
        }
        Commands::List {
            page,
            limit,
            search,
        } => commands::list_characters(&api_client, &token_store, *page, *limit, search).await,
        Commands::Releases { command } => {
            match releases::run(&api_client, &token_store, command).await {
                Ok(0) => Ok(()),
                Ok(code) => std::process::exit(code),
                Err(e) => Err(e),
            }
        }
    };

    if let Err(e) = result {
        tracing::error!("{}", e);
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
