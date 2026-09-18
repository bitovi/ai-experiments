# frozen_string_literal: true

require "minitest/autorun"
require "net/http"
require_relative "server"

class HelloWorldServerTest < Minitest::Test
  def setup
    @server = HelloWorldServer.new(port: 0).start
    @base_uri = "http://127.0.0.1:#{@server.port}"
  end

  def teardown
    @server.stop
  end

  def test_hello_handler
    response = get("/")
    assert_equal "200", response.code
    assert_equal "Hello, World!", response.body
    assert_equal "text/plain; charset=utf-8", response["Content-Type"]
  end

  def test_hello_handler_not_found
    response = get("/nonexistent")
    assert_equal "404", response.code
  end

  def test_hello_handler_wrong_method
    response = Net::HTTP.post(URI("#{@base_uri}/"), "")
    assert_equal "404", response.code
  end

  def test_healthz_handler
    response = get("/healthz")
    assert_equal "200", response.code
    assert_equal "ok", response.body
  end

  def test_readyz_handler
    response = get("/readyz")
    assert_equal "200", response.code
    assert_equal "ok", response.body
  end

  private

  def get(path)
    Net::HTTP.get_response(URI("#{@base_uri}#{path}"))
  end
end

class ListenPortTest < Minitest::Test
  def teardown
    ENV.delete("PORT")
  end

  def test_default_port
    ENV.delete("PORT")
    assert_equal 8080, HelloWorldServer.listen_port
  end

  def test_port_from_env
    ENV["PORT"] = "9090"
    assert_equal 9090, HelloWorldServer.listen_port
  end
end
