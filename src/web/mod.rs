pub mod routes;

use axum::Router;
use sqlx::PgPool;

pub fn create_router(pool: PgPool) -> Router {
    routes::build_routes(pool)
}
