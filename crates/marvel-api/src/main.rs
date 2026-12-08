use std::sync::Arc;

use clap::Parser;
use salvo::cors::Cors;
use salvo::http::Method;
use salvo::prelude::*;

use marvel_api::{create_router, state::build_state};
use marvel_infrastructure::{AppConfig, Database};

#[derive(Parser, Debug)]
#[command(
    name = "marvel-api",
    version,
    about = "Marvel Character Management API Server"
)]
struct Cli {
    #[arg(short = 'H', long, default_value = "0.0.0.0")]
    host: String,

    #[arg(short, long, default_value_t = 8080)]
    port: u16,

    #[arg(long, default_value = "development")]
    env: String,

    #[arg(long, default_value = "./config")]
    config_dir: String,

    #[arg(long, default_value = "./migrations")]
    migrations_dir: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let config = AppConfig::from_env()?;

    marvel_api::middleware::LoggingMiddleware::init_tracing(
        &config.logging.level,
        &config.logging.format,
    );

    let host = config.server.host.clone();
    let port = config.server.port;

    tracing::info!(
        "Starting marvel-api server on {}:{} (env: {})",
        host,
        port,
        cli.env
    );

    let database = Arc::new(
        Database::new(
            &config.database.url,
            config.database.pool_size,
            config.database.connect_timeout,
        )
        .await?,
    );

    if database.health_check().await {
        tracing::info!("Database connection established");
    } else {
        tracing::error!("Database health check failed");
        std::process::exit(1);
    }

    let state = Arc::new(build_state(config, database)?);

    let router = create_router(state);

    let cors = Cors::new()
        .allow_origin(["http://localhost:8081", "http://127.0.0.1:8081"])
        .allow_methods(vec![
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(vec!["content-type", "authorization"])
        .max_age(3600);

    let service = Service::new(router).hoop(cors.into_handler());

    let addr = format!("{}:{}", host, port);
    tracing::info!("Listening on {}", addr);

    let acceptor = TcpListener::new(addr).bind().await;
    Server::new(acceptor).serve(service).await;

    Ok(())
}
