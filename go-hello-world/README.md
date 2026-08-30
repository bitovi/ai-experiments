# go-hello-world

A minimal Go HTTP server that returns "Hello, World!" and exposes standard
health and readiness endpoints.

## Endpoints

| Method | Path       | Description                          | Response          |
|--------|------------|---------------------------------------|--------------------|
| GET    | `/`        | Hello world greeting                  | `200 Hello, World!` |
| GET    | `/healthz` | Liveness probe                        | `200 ok`            |
| GET    | `/readyz`  | Readiness probe                       | `200 ok`            |

Any other path returns `404 Not Found`.

## Requirements

- Go 1.24 or later

## Running

```sh
go run .
```

By default the server listens on port `8080`. Set the `PORT` environment
variable to use a different port:

```sh
PORT=9090 go run .
```

Then, in another terminal:

```sh
curl http://localhost:8080/
curl http://localhost:8080/healthz
curl http://localhost:8080/readyz
```

## Building

```sh
go build -o go-hello-world .
```

## Testing

```sh
go test ./...
```
