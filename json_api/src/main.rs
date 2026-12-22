
use axum::{
    routing::{get, post},
    Json,
    Router,
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use tokio::net::TcpListener;

#[derive(Serialize, Deserialize)]
struct Message {
    message: String,
}

async fn health() -> Json<Value> {
    Json(json!({
        "success": true,
        "message": "API server is running"
    }))
}

async fn echo(Json(payload): Json<Message>) -> Json<Value> {
    Json(json!({
        "success": true,
        "received": payload.message
    }))
}

#[tokio::main]
async fn main() {
  let app =  Router::new()
    .route("/health", get(health))
    .route("/echo", post(echo));

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
