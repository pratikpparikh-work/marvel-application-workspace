use std::process::ExitCode;

use marvel_api::bootstrap;
use marvel_api::middleware;
use marvel_infrastructure::{AppConfig, Database};

fn main() -> ExitCode {
    let config = match AppConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to load config: {}", e);
            return ExitCode::FAILURE;
        }
    };

    middleware::init_tracing(&config.logging.level, &config.logging.format);

    tracing::info!(
        "Configuring marvel-api on {}:{}",
        config.server.host,
        config.server.port
    );

    bootstrap::application(config)
        .booted(|_app| async move {
            let database = Database::new("", 0, 0).await?;
            if database.health_check().await {
                tracing::info!("Database connection established");
            } else {
                tracing::warn!("Database health check failed");
            }
            laravel::Result::Ok(())
        })
        .run()
}
