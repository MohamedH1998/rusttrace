use axum::extract::State;
use axum::{Json, Router, routing::get, routing::post};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

#[derive(Debug, Serialize, Deserialize, Clone)]
struct TraceEvent {
    request_id: String,
    duration: u32,
    timestamp: u64,
    route: String,
    event_type: String,
}

type TraceStore = Arc<Mutex<Vec<TraceEvent>>>;

async fn hello() -> &'static str {
    "Hello from rusttrace!"
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "rusttrace"
    }))
}

async fn add_trace(State(store): State<TraceStore>, Json(event): Json<TraceEvent>) -> Json<Value> {
    let mut traces = store.lock().unwrap();
    traces.push(event.clone());
    Json(json!({
        "status": "added",
        "request_id": event.request_id
    }))
}

async fn get_traces(State(store): State<TraceStore>) -> Json<Vec<TraceEvent>> {
    let traces = store.lock().unwrap();
    Json(traces.clone())
}

#[tokio::main]
async fn main() {
    let store: TraceStore = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/", get(hello))
        .route("/health", get(health))
        .route("/trace", post(add_trace))
        .route("/traces", get(get_traces))
        .with_state(store);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🚀 Server running on http://{}", addr);
    println!("Try: curl <http://localhost:3000/>");
    println!("Try: curl <http://localhost:3000/health>");
    println!("Press Ctrl+C to stop");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
