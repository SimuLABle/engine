use std::net::SocketAddr;

use axum::{Router, routing::get};

fn build_addr() -> SocketAddr {
    let host: String = std::env::var("ENGINE_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port: String = std::env::var("ENGINE_PORT").unwrap_or_else(|_| "3001".to_owned());

    format!("{}:{}", host, port)
        .parse()
        .expect("ENGINE_HOST:ENGINE_PORT must be a valid socket address, e.g. 127.0.0.1:3000")
}

fn build_router() -> Router {
    let router = Router::new().route("/", get(|| async { "Hello, engine!" }));

    Router::new().nest("/api", router)
}

pub async fn start() {
    // build our application with a single route
    let app = build_router();

    // set the address for the server to listen on
    let addr = build_addr();

    // start the server
    println!("Server running on http://{}", addr);

    // run our app with hyper, listening globally on port 3001
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
