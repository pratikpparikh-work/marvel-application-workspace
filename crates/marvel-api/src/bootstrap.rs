use std::sync::Arc;
use std::time::Duration;

use laravel::config::database::ConnectionConfig;
use laravel::foundation::ApplicationBuilder;

use marvel_infrastructure::{AppConfig, Database};

use crate::handlers::error;
use crate::middleware;
use crate::routes::api;
use crate::state::{AppState, build_state};

pub const DB_CONNECTION: &str = "default";
pub const API_PREFIX: &str = "/api/v1";

laravel::db::migrations!(pub fn migrations = "../../migrations");

pub fn application(config: AppConfig) -> ApplicationBuilder {
    let server_config = config.clone();
    let state_config = config;

    laravel::Application::configure()
        .with_config(move |laravel_config, _env| {
            laravel_config.server.host = server_config.server.host.clone();
            laravel_config.server.port = server_config.server.port;

            let mut connection = ConnectionConfig::new(server_config.database.url.clone());
            connection.max_connections = server_config.database.pool_size;
            connection.acquire_timeout =
                Duration::from_secs(server_config.database.connect_timeout).into();
            laravel_config.database.default = DB_CONNECTION.into();
            laravel_config
                .database
                .add_connection(DB_CONNECTION, connection);
        })
        .with_routing(|routing, _| {
            routing.api_prefix(API_PREFIX).api(api::routes);
        })
        .with_migrations(migrations())
        .with_middleware(|middleware_config, _| {
            middleware_config.append(middleware::rate_limit_middleware);
        })
        .with_errors(|errors, _| {
            error::register(errors);
        })
        .with_services(move |registrar| {
            registrar.singleton::<AppState, _, _>(move |_app| {
                let config = state_config.clone();
                async move {
                    let database = Arc::new(
                        Database::new(
                            &config.database.url,
                            config.database.pool_size,
                            config.database.connect_timeout,
                        )
                        .await?,
                    );
                    let state = build_state(config, database).await?;
                    Ok(state)
                }
            });
        })
}
