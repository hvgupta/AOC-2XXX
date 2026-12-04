use std::println;

use axum::{Json, Router, response::IntoResponse, routing::get};
use serde_json::json;

mod file_reader;
mod solver_traits;
mod library;
mod y2025;
mod y2026;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/run/{year}/{day}/{part}", get(run_day_part))
        .route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server started successfully at 0.0.0.0:3000");
    match axum::serve(listener, app).await {
        Ok(()) => println!("something is in here"),
        Err(err_msg) =>println!("THIS IS THE ERROR OMG: {:?}", err_msg)
    };
}

async fn health() -> impl IntoResponse {
    Json(json!({"status": "ok"}))
}

async fn run_day_part(
    axum::extract::Path((year, day_number, part)): axum::extract::Path<(u16, String, u8)>,
) -> impl IntoResponse {
    println!("Received request for day {} part {}", day_number, part);
    let output = match year {
        2025 => y2025::run_year(day_number, part),
        2026 => y2026::run_year(day_number, part),
        _ => return Json(json!({"error": "Invalid day number, the days are 1 to 12"})),
    };

    Json(json!({"output": output}))
}
