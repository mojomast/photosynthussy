use axum::{
    routing::{get, post},
    Json, Router,
};
use photosynth::{Analyzer, BotanicalAnalysis, PerformanceProfile};
use serde_json::json;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "healthy" }))
}

async fn info() -> Json<serde_json::Value> {
    Json(json!({
        "name": "photosynth",
        "version": "0.1.0",
        "description": "Botanical performance profiling via photosynthesis physiology",
        "endpoints": {
            "GET /": "This info page",
            "GET /health": "Health check",
            "POST /analyze": "Accepts JSON performance data, returns botanical analysis"
        }
    }))
}

async fn analyze(Json(profile): Json<PerformanceProfile>) -> Json<BotanicalAnalysis> {
    let analysis = Analyzer::analyze(&profile);
    Json(analysis)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "photosynth=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/", get(info))
        .route("/health", get(health))
        .route("/analyze", post(analyze))
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = "0.0.0.0:3000".parse().unwrap();
    tracing::info!("Photosynth listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
