use laravel::routing::Router;

use crate::handlers::{
    appearance_handler, auth_handler, character_handler, favorite_handler, health, power_handler,
    release_handler, roster_handler, sync_handler, team_handler,
};
use crate::middleware::auth_middleware;

pub fn routes(route: &mut Router) {
    route.get("/health", health::health);

    route.post("/auth/register", auth_handler::register);
    route.post("/auth/login", auth_handler::login);
    route.post("/auth/refresh", auth_handler::refresh);
    route.post("/auth/logout", auth_handler::logout);

    route.middleware(auth_middleware).group(protected);
}

fn protected(route: &mut Router) {
    route.get("/characters", character_handler::list);
    route.get("/characters/{id}", character_handler::get);
    route.put("/characters/{id}", character_handler::update);
    route.delete("/characters/{id}", character_handler::delete);
    route.get("/characters/{id}/powers", character_handler::get_powers);

    route.get("/teams", team_handler::list);
    route.post("/teams", team_handler::create);
    route.get("/teams/{id}", team_handler::get);
    route.put("/teams/{id}", team_handler::update);
    route.delete("/teams/{id}", team_handler::delete);

    route.get("/powers", power_handler::list);
    route.post("/powers", power_handler::create);
    route.get("/powers/{id}", power_handler::get);
    route.put("/powers/{id}", power_handler::update);
    route.delete("/powers/{id}", power_handler::delete);

    route.get("/appearances/{id}", appearance_handler::get);
    route.put("/appearances/{id}", appearance_handler::update);
    route.delete("/appearances/{id}", appearance_handler::delete);
    route.get(
        "/characters/{character_id}/appearances",
        appearance_handler::list_by_character,
    );
    route.post(
        "/characters/{character_id}/appearances",
        appearance_handler::create,
    );

    route.get("/favorites", favorite_handler::list);
    route.post("/favorites/{character_id}", favorite_handler::add);
    route.delete("/favorites/{character_id}", favorite_handler::remove);

    route.get("/rosters", roster_handler::list);
    route.post("/rosters", roster_handler::create);
    route.get("/rosters/{id}", roster_handler::get);
    route.put("/rosters/{id}", roster_handler::update);
    route.delete("/rosters/{id}", roster_handler::delete);
    route.post("/rosters/{id}/characters", roster_handler::add_character);
    route.delete(
        "/rosters/{id}/characters/{character_id}",
        roster_handler::remove_character,
    );

    route.get("/releases", release_handler::list);
    route.get("/releases/summary", release_handler::summary);
    route.get("/releases/{id}", release_handler::get);
    route.get(
        "/characters/{character_id}/releases",
        release_handler::list_by_character,
    );

    route.get("/sync/id/{id}", sync_handler::sync_single);
    route.get("/sync/search", sync_handler::search);
    route.post("/sync/releases/movies", sync_handler::sync_movies);
    route.post("/sync/releases/comics", sync_handler::sync_comics);
    route.get("/sync/releases/discover", sync_handler::discover);
    route.get("/sync/releases/status", sync_handler::release_status);
}
