import http.client
import os
import threading
import unittest

from server import listen_port, make_server


class ServerTestCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = make_server(port=0)
        cls.port = cls.server.server_address[1]
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.thread.join()
        cls.server.server_close()

    def request(self, method, path):
        conn = http.client.HTTPConnection("localhost", self.port)
        try:
            conn.request(method, path)
            resp = conn.getresponse()
            body = resp.read().decode("utf-8")
            return resp.status, body, resp.getheader("Content-Type")
        finally:
            conn.close()

    def test_hello_handler(self):
        status, body, content_type = self.request("GET", "/")
        self.assertEqual(status, 200)
        self.assertEqual(body, "Hello, World!")
        self.assertEqual(content_type, "text/plain; charset=utf-8")

    def test_hello_handler_not_found(self):
        status, _, _ = self.request("GET", "/nonexistent")
        self.assertEqual(status, 404)

    def test_healthz_handler(self):
        status, body, _ = self.request("GET", "/healthz")
        self.assertEqual(status, 200)
        self.assertEqual(body, "ok")

    def test_readyz_handler(self):
        status, body, _ = self.request("GET", "/readyz")
        self.assertEqual(status, 200)
        self.assertEqual(body, "ok")


class ListenPortTestCase(unittest.TestCase):
    def test_default_port(self):
        os.environ.pop("PORT", None)
        self.assertEqual(listen_port(), 8080)

    def test_port_from_env(self):
        os.environ["PORT"] = "9090"
        try:
            self.assertEqual(listen_port(), 9090)
        finally:
            os.environ.pop("PORT", None)


if __name__ == "__main__":
    unittest.main()
