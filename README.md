# Rust Learning Project

Playing around with Rust and learning the basics.

## Simple REST API server

This project is a simple REST API server that collects and stores trace events. Built while learning:
- Axum web framework
- Async Rust with Tokio
- Shared state with `Arc<Mutex<T>>`
- JSON serialization with Serde

## Running It

```bash
cargo run
```

Server starts on `http://localhost:3000`

## Endpoints

- `GET /health` - Health check
- `POST /trace` - Add a trace event (JSON)
- `GET /traces` - Get all traces

## Example

```bash
# Add a trace
curl -X POST http://localhost:3000/trace \
  -H "Content-Type: application/json" \
  -d '{"request_id":"test","duration":100,"timestamp":1234,"route":"/api","event_type":"request"}'

# Get all traces
curl http://localhost:3000/traces
```