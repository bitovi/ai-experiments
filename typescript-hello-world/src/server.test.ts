import assert from "node:assert/strict";
import test from "node:test";
import http from "node:http";
import { AddressInfo } from "node:net";
import { createServer } from "./server";

async function withServer<T>(fn: (baseUrl: string) => Promise<T>): Promise<T> {
  const server = createServer();
  await new Promise<void>((resolve) => server.listen(0, resolve));
  const { port } = server.address() as AddressInfo;
  try {
    return await fn(`http://127.0.0.1:${port}`);
  } finally {
    await new Promise<void>((resolve, reject) =>
      server.close((err) => (err ? reject(err) : resolve()))
    );
  }
}

function get(url: string): Promise<{ status: number; body: string }> {
  return new Promise((resolve, reject) => {
    http
      .get(url, (res) => {
        let body = "";
        res.on("data", (chunk) => (body += chunk));
        res.on("end", () =>
          resolve({ status: res.statusCode ?? 0, body })
        );
      })
      .on("error", reject);
  });
}

test("GET / returns Hello, World!", async () => {
  await withServer(async (baseUrl) => {
    const { status, body } = await get(`${baseUrl}/`);
    assert.equal(status, 200);
    assert.equal(body, "Hello, World!");
  });
});

test("GET /healthz returns ok", async () => {
  await withServer(async (baseUrl) => {
    const { status, body } = await get(`${baseUrl}/healthz`);
    assert.equal(status, 200);
    assert.equal(body, "ok");
  });
});

test("GET /readyz returns ok", async () => {
  await withServer(async (baseUrl) => {
    const { status, body } = await get(`${baseUrl}/readyz`);
    assert.equal(status, 200);
    assert.equal(body, "ok");
  });
});

test("GET /unknown returns 404", async () => {
  await withServer(async (baseUrl) => {
    const { status } = await get(`${baseUrl}/unknown`);
    assert.equal(status, 404);
  });
});
