use std::env;
use std::println;

use axum::{Json, Router, response::IntoResponse, routing::get};
use serde_json::json;

mod file_reader;
mod library;
mod solver_traits;
mod y2025;
mod y2026;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.first().map(String::as_str) == Some("--api") {
        let rt = tokio::runtime::Runtime::new().unwrap_or_else(|err| {
            eprintln!("Failed to create Tokio runtime: {err}");
            std::process::exit(1);
        });
        rt.block_on(run_api());
        return;
    }

    if args.len() != 3 {
        eprintln!("Usage:");
        eprintln!("  cargo run -- --api");
        eprintln!("  cargo run -- <year> <day> <part>");
        std::process::exit(1);
    }

    let year: u16 = args[0].parse().unwrap_or_else(|_| {
        eprintln!("Invalid year: {}", args[0]);
        std::process::exit(1);
    });
    let day_number = args[1].clone();
    let part: u8 = args[2].parse().unwrap_or_else(|_| {
        eprintln!("Invalid part: {}", args[2]);
        std::process::exit(1);
    });

    match execute_day_part(year, day_number, part) {
        Ok(output) => println!("{output}"),
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
    }
}

async fn run_api() {
    let app = Router::new()
        .route("/run/{year}/{day}/{part}", get(run_day_part))
        .route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server started successfully at 0.0.0.0:3000");
    match axum::serve(listener, app).await {
        Ok(()) => println!("something is in here"),
        Err(err_msg) => println!("THIS IS THE ERROR OMG: {:?}", err_msg),
    };
}

fn execute_day_part(year: u16, day_number: String, part: u8) -> Result<String, String> {
    match year {
        2025 => Ok(y2025::run_year(day_number, part)),
        2026 => Ok(y2026::run_year(day_number, part)),
        _ => Err(format!("Unsupported year: {year} (expected 2025 or 2026)")),
    }
}

async fn health() -> impl IntoResponse {
    Json(json!({"status": "ok"}))
}

async fn run_day_part(
    axum::extract::Path((year, day_number, part)): axum::extract::Path<(u16, String, u8)>,
) -> impl IntoResponse {
    println!("Received request for day {} part {}", day_number, part);
    match execute_day_part(year, day_number, part) {
        Ok(output) => Json(json!({"output": output})),
        Err(error) => Json(json!({"error": error})),
    }
}
