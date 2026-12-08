pub mod config;
pub mod modules;

use axum::Router;

pub fn build_app() -> Router {
    Router::new().merge(modules::health::routes())
}
