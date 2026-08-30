# python-hello-world

A minimal Python HTTP server that returns "Hello, World!" and exposes
standard health and readiness endpoints. Built with only the Python
standard library (`http.server`) — no external dependencies.

## Endpoints

| Method | Path       | Description                          | Response          |
|--------|------------|---------------------------------------|--------------------|
| GET    | `/`        | Hello world greeting                  | `200 Hello, World!` |
| GET    | `/healthz` | Liveness probe                        | `200 ok`            |
| GET    | `/readyz`  | Readiness probe                       | `200 ok`            |

Any other path returns `404 Not Found`.

## Requirements

- Python 3.9 or later

## Running

```sh
python3 server.py
```

By default the server listens on port `8080`. Set the `PORT` environment
variable to use a different port:

```sh
PORT=9090 python3 server.py
```

Then, in another terminal:

```sh
curl http://localhost:8080/
curl http://localhost:8080/healthz
curl http://localhost:8080/readyz
```

## Testing

```sh
python3 -m unittest discover -v
```
