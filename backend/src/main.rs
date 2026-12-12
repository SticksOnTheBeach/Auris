use axum::{Router, routing::get};

mod handlers;
use handlers::hello_world;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new().route("/api", get(hello_world));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server started successfully at 0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}