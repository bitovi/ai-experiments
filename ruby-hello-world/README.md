# ruby-hello-world

A minimal Ruby HTTP server that returns "Hello, World!" and exposes
standard health and readiness endpoints. Built with only the Ruby
standard library (`socket`) — no external dependencies.

## Endpoints

| Method | Path       | Description                          | Response          |
|--------|------------|---------------------------------------|--------------------|
| GET    | `/`        | Hello world greeting                  | `200 Hello, World!` |
| GET    | `/healthz` | Liveness probe                        | `200 ok`            |
| GET    | `/readyz`  | Readiness probe                       | `200 ok`            |

Any other path (or non-`GET` method) returns `404 Not Found`.

## Requirements

- Ruby 3.0 or later

## Running

```sh
ruby server.rb
```

By default the server listens on port `8080`. Set the `PORT` environment
variable to use a different port:

```sh
PORT=9090 ruby server.rb
```

Then, in another terminal:

```sh
curl http://localhost:8080/
curl http://localhost:8080/healthz
curl http://localhost:8080/readyz
```

## Testing

```sh
ruby server_test.rb
```
