# rust-hello-world

A minimal Rust HTTP server that returns "Hello, World!" and exposes
standard health and readiness endpoints. Built with only the Rust
standard library (`std::net`) — no external dependencies.

## Endpoints

| Method | Path       | Description                          | Response          |
|--------|------------|---------------------------------------|--------------------|
| GET    | `/`        | Hello world greeting                  | `200 Hello, World!` |
| GET    | `/healthz` | Liveness probe                        | `200 ok`            |
| GET    | `/readyz`  | Readiness probe                       | `200 ok`            |

Any other path (or non-`GET` method) returns `404 Not Found`.

## Requirements

- Rust 1.80 or later (edition 2024)

## Running

```sh
cargo run
```

By default the server listens on port `8080`. Set the `PORT` environment
variable to use a different port:

```sh
PORT=9090 cargo run
```

Then, in another terminal:

```sh
curl http://localhost:8080/
curl http://localhost:8080/healthz
curl http://localhost:8080/readyz
```

## Building

```sh
cargo build --release
```

## Testing

```sh
cargo test
```
