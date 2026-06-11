mod handlers;
mod errors;
mod state;
mod models;

use axum::{
    routing::{get, post},
    Router,
};

use crate::{
    handlers::*,
    state::AppState,
};

use std::sync::{Arc, Mutex};


#[tokio::main]
async fn main() {

    let state = AppState {
        users: Arc::new(Mutex::new(Vec::new())),
    };

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await.unwrap();
    
    let app = Router::new()
    .route("/health", get(health_check))
    .route("/users", get(get_users).post(create_user))
    .route("/users/{id}", get(get_users_by_id))
    .with_state(state);



    println!("server running on 127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
