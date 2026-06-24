use axum::{Json, Router, extract::Query, routing::get};

mod models;
mod routes;
use models::{Params, Server};
use routes::{ascended, evolved};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/ascended", get(ascended))
        .route("/evolved", get(evolved));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn ascended(Query(params): Query<Params>) -> Json<Vec<Server>> {
    let response = ascended::lookup::get(params).await;
    Json(response)
}

async fn evolved(Query(params): Query<Params>) -> Json<Vec<Server>> {
    let response = evolved::lookup::get(params).await;
    Json(response)
}
