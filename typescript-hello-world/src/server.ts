import http, { IncomingMessage, ServerResponse } from "node:http";

function sendText(res: ServerResponse, status: number, body: string): void {
  res.writeHead(status, { "Content-Type": "text/plain; charset=utf-8" });
  res.end(body);
}

export function requestListener(req: IncomingMessage, res: ServerResponse): void {
  const path = (req.url ?? "/").split("?")[0];

  if (req.method !== "GET") {
    sendText(res, 404, "Not Found");
    return;
  }

  switch (path) {
    case "/":
      sendText(res, 200, "Hello, World!");
      break;
    case "/healthz":
      sendText(res, 200, "ok");
      break;
    case "/readyz":
      sendText(res, 200, "ok");
      break;
    default:
      sendText(res, 404, "Not Found");
  }
}

export function createServer(): http.Server {
  return http.createServer(requestListener);
}

function listenPort(): number {
  const port = process.env.PORT;
  return port ? Number(port) : 8080;
}

if (require.main === module) {
  const port = listenPort();
  const server = createServer();
  server.listen(port, () => {
    console.log(`typescript-hello-world listening on :${port}`);
  });
}
