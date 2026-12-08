use salvo::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

#[handler]
pub async fn health(_req: &mut Request, _depot: &mut Depot, res: &mut Response) {
    res.render(Json(HealthResponse {
        status: "ok",
        version: "0.1.0",
    }));
}
