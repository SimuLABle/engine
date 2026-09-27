use axum::{Router, routing::get};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new().route("/", get(|| async { "Hello, engine!" }));

    // set the address for the server to listen on
    let addr: SocketAddr = "127.0.0.1:3001".parse().unwrap();

    // start the server
    println!("Server running on http://{}", addr);

    // run our app with hyper, listening globally on port 3001
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
