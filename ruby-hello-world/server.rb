#!/usr/bin/env ruby
# frozen_string_literal: true

# A minimal HTTP server that responds with "Hello, World!" and exposes
# standard health and readiness endpoints. Built with only the Ruby
# standard library (`socket`) -- no external dependencies.

require "socket"

class HelloWorldServer
  ROUTES = {
    "/" => "Hello, World!",
    "/healthz" => "ok",
    "/readyz" => "ok"
  }.freeze

  def self.listen_port
    Integer(ENV.fetch("PORT", "8080"))
  end

  def initialize(port: nil)
    @tcp_server = TCPServer.new(port || self.class.listen_port)
  end

  def port
    @tcp_server.addr[1]
  end

  def start
    @thread = Thread.new { accept_loop }
    self
  end

  def stop
    @tcp_server.close
    @thread&.join
  end

  private

  def accept_loop
    loop do
      client = @tcp_server.accept
      Thread.new(client) { |c| handle_client(c) }
    end
  rescue IOError, Errno::EBADF
    # Raised when the listening socket is closed while accept is blocked.
  end

  def handle_client(client)
    request_line = client.gets
    return if request_line.nil?

    method, path, = request_line.split(" ")
    consume_headers(client)

    status, body = response_for(method, path)
    write_response(client, status, body)
  ensure
    client.close
  end

  def consume_headers(client)
    while (line = client.gets)
      break if line.chomp.empty?
    end
  end

  def response_for(method, path)
    return [404, "Not Found"] unless method == "GET"

    body = ROUTES[path]
    body ? [200, body] : [404, "Not Found"]
  end

  def write_response(client, status, body)
    reason = status == 200 ? "OK" : "Not Found"
    client.write("HTTP/1.1 #{status} #{reason}\r\n")
    client.write("Content-Type: text/plain; charset=utf-8\r\n")
    client.write("Content-Length: #{body.bytesize}\r\n")
    client.write("Connection: close\r\n")
    client.write("\r\n")
    client.write(body)
  end
end

if __FILE__ == $PROGRAM_NAME
  port = HelloWorldServer.listen_port
  server = HelloWorldServer.new(port: port).start
  puts "ruby-hello-world listening on :#{port}"

  begin
    sleep
  rescue Interrupt
    puts "\nShutting down..."
  ensure
    server.stop
  end
end
