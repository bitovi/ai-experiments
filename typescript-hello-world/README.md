# typescript-hello-world

A minimal TypeScript HTTP server that returns "Hello, World!" and exposes
standard health and readiness endpoints. Built with only the Node.js
standard library (`node:http`) — no framework dependencies.

## Endpoints

| Method | Path       | Description                          | Response          |
|--------|------------|---------------------------------------|--------------------|
| GET    | `/`        | Hello world greeting                  | `200 Hello, World!` |
| GET    | `/healthz` | Liveness probe                        | `200 ok`            |
| GET    | `/readyz`  | Readiness probe                       | `200 ok`            |

Any other path (or non-GET method) returns `404 Not Found`.

## Requirements

- Node.js 18 or later

## Install

```sh
npm install
```

## Running

```sh
npm run build
npm start
```

By default the server listens on port `8080`. Set the `PORT` environment
variable to use a different port:

```sh
PORT=9090 npm start
```

Then, in another terminal:

```sh
curl http://localhost:8080/
curl http://localhost:8080/healthz
curl http://localhost:8080/readyz
```

## Testing

```sh
npm test
```
