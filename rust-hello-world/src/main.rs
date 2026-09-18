//! A minimal HTTP server that responds with "Hello, World!" and exposes
//! standard health and readiness endpoints.

use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

/// A response the router produces for a given request: HTTP status code,
/// reason phrase, and response body.
struct Response {
    status: u16,
    reason: &'static str,
    body: &'static str,
}

/// Routes a method and path to a response. Kept free of any I/O so it can
/// be exercised directly by tests without binding to a real socket.
fn route(method: &str, path: &str) -> Response {
    if method != "GET" {
        return Response {
            status: 404,
            reason: "Not Found",
            body: "",
        };
    }

    match path {
        "/" => Response {
            status: 200,
            reason: "OK",
            body: "Hello, World!",
        },
        "/healthz" => Response {
            status: 200,
            reason: "OK",
            body: "ok",
        },
        "/readyz" => Response {
            status: 200,
            reason: "OK",
            body: "ok",
        },
        _ => Response {
            status: 404,
            reason: "Not Found",
            body: "",
        },
    }
}

/// Parses the HTTP method and path out of a request line such as
/// `GET /healthz HTTP/1.1`.
fn parse_request_line(line: &str) -> Option<(String, String)> {
    let mut parts = line.split_whitespace();
    let method = parts.next()?;
    let path = parts.next()?;
    Some((method.to_string(), path.to_string()))
}

fn handle_connection(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;

    let mut stream = stream;
    let Some((method, path)) = parse_request_line(&request_line) else {
        return Ok(());
    };

    let response = route(&method, &path);
    let body = response.body;
    let payload = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        response.status,
        response.reason,
        body.len(),
        body
    );
    stream.write_all(payload.as_bytes())?;
    stream.flush()
}

fn listen_addr() -> String {
    match env::var("PORT") {
        Ok(port) if !port.is_empty() => format!("0.0.0.0:{port}"),
        _ => "0.0.0.0:8080".to_string(),
    }
}

fn main() -> std::io::Result<()> {
    let addr = listen_addr();
    let listener = TcpListener::bind(&addr)?;
    println!("rust-hello-world listening on {addr}");

    for stream in listener.incoming() {
        let stream = stream?;
        if let Err(err) = handle_connection(stream) {
            eprintln!("error handling connection: {err}");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_handler_returns_greeting() {
        let response = route("GET", "/");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "Hello, World!");
    }

    #[test]
    fn hello_handler_not_found_for_unknown_path() {
        let response = route("GET", "/nonexistent");
        assert_eq!(response.status, 404);
    }

    #[test]
    fn healthz_handler_returns_ok() {
        let response = route("GET", "/healthz");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "ok");
    }

    #[test]
    fn readyz_handler_returns_ok() {
        let response = route("GET", "/readyz");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "ok");
    }

    #[test]
    fn non_get_method_returns_not_found() {
        let response = route("POST", "/");
        assert_eq!(response.status, 404);
    }

    // Combined into one test (rather than two `#[test]` fns) because cargo
    // test runs tests in parallel by default, and both cases mutate the
    // same process-wide `PORT` env var.
    #[test]
    fn listen_addr_honors_port_env_var() {
        // SAFETY: no other test reads or writes `PORT`, so this process-wide
        // mutation cannot race with concurrently running tests.
        unsafe {
            env::remove_var("PORT");
        }
        assert_eq!(listen_addr(), "0.0.0.0:8080");

        unsafe {
            env::set_var("PORT", "9090");
        }
        assert_eq!(listen_addr(), "0.0.0.0:9090");

        unsafe {
            env::remove_var("PORT");
        }
    }

    #[test]
    fn parse_request_line_extracts_method_and_path() {
        let parsed = parse_request_line("GET /healthz HTTP/1.1\r\n");
        assert_eq!(parsed, Some(("GET".to_string(), "/healthz".to_string())));
    }

    #[test]
    fn parse_request_line_rejects_malformed_input() {
        assert_eq!(parse_request_line(""), None);
    }
}
