use axum::Router;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use std::env;

pub mod db;
pub mod models;
pub mod routes;
pub mod schema;
pub mod seed;

#[tokio::main]
async fn main() {
    let pool = db::establish_connection();
    db::run_migrations(&pool);
    seed::seed_db(&pool);

    let args: Vec<String> = env::args().collect();
    if args.len() >= 3 && args[1] == "seed-samples" {
        if let Ok(count) = args[2].parse::<i32>() {
            seed::seed_samples(&pool, count);
            println!("Seeding complete. Exiting.");
            return;
        } else {
            println!("Invalid count provided.");
            return;
        }
    }

    let app = Router::new()
        .nest("/api", routes::api_routes())
        .layer(CorsLayer::permissive())
        .with_state(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    println!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
