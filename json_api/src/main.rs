use axum::{
    extract::State,
    routing::{get,post},
    Json,
    Router
};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::net::TcpListener;
use serde::{Deserialize,Serialize};
use serde_json::{json, Value};

#[derive(Serialize,Deserialize)]
struct Message{
    message : String,
}
#[derive(Clone)]
struct AppState {
    counter: Arc<Mutex<u64>>,
}



async fn bukunmi(State(state): State<AppState>) -> Json<Value>{
   let mut count = state.counter.lock().await;
    *count += 1;
    Json(json!({
        "message": format!("Message Gotten Bitch {}",count )
    }))
}

async fn wayne(Json(payload):Json<Message>) -> Json<Value>{
     Json(json!({
        "success": true,
        "received": payload.message
    }))
}


#[tokio::main]
async fn main() {
    
  let state = AppState {
    
        counter: Arc::new(Mutex::new(0)),
    };
  let app =  Router::new()
    .route("/bukunmi", get(bukunmi))
    .route("/wayne", post(wayne))
    .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:3000").await
        .unwrap();

    println!("Server running on muhahhahahahahh");

    axum::serve(listener, app).await
        .unwrap();
}
