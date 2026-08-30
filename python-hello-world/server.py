"""A minimal HTTP server that responds with "Hello, World!" and exposes
standard health and readiness endpoints.
"""

import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class HelloWorldHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/":
            self._respond(200, "Hello, World!")
        elif self.path == "/healthz":
            self._respond(200, "ok")
        elif self.path == "/readyz":
            self._respond(200, "ok")
        else:
            self._respond(404, "Not Found")

    def _respond(self, status, body):
        encoded = body.encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(encoded)))
        self.end_headers()
        self.wfile.write(encoded)

    def log_message(self, format, *args):
        pass


def listen_port():
    return int(os.environ.get("PORT", "8080"))


def make_server(port=None):
    return ThreadingHTTPServer(("", port if port is not None else listen_port()), HelloWorldHandler)


def main():
    port = listen_port()
    server = make_server(port)
    print(f"python-hello-world listening on :{port}")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
