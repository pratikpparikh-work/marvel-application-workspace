use laravel::Application;
use laravel::testing::prelude::*;

use marvel_api::bootstrap;
use marvel_infrastructure::AppConfig;

fn create() -> Application {
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config");
    let config = AppConfig::load("test", config_dir).expect("test config should load");
    bootstrap::application(config).create()
}

#[laravel::test(app = create)]
async fn health_is_public_under_api_v1(app: Application) {
    app.get("/api/v1/health")
        .await
        .assert_ok()
        .assert_json_path("status", "ok");
}

#[laravel::test(app = create)]
async fn api_prefix_is_not_doubled(app: Application) {
    app.get("/api/api/v1/health").await.assert_status(404);
    app.get("/api/health").await.assert_status(404);
}

#[laravel::test(app = create)]
async fn protected_routes_require_a_bearer_token(app: Application) {
    for path in [
        "/api/v1/characters",
        "/api/v1/teams",
        "/api/v1/powers",
        "/api/v1/favorites",
        "/api/v1/rosters",
        "/api/v1/sync/search?q=hulk",
    ] {
        app.get(path).await.assert_status(401);
    }
}

#[laravel::test(app = create)]
async fn invalid_bearer_token_is_rejected(app: Application) {
    app.get("/api/v1/characters")
        .token("not-a-valid-token")
        .await
        .assert_status(401);
}

#[laravel::test(app = create)]
async fn malformed_body_renders_the_api_error_format(app: Application) {
    app.post("/api/v1/auth/login")
        .json(json!({ "unexpected": true }))
        .await
        .assert_status(400)
        .assert_json_path("error.code", "VALIDATION_ERROR");
}

#[laravel::test(app = create)]
async fn logout_without_token_is_unauthorized(app: Application) {
    app.post("/api/v1/auth/logout").await.assert_status(401);
}
