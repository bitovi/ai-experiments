package main

import (
	"net/http"
	"net/http/httptest"
	"testing"
)

func doRequest(t *testing.T, method, path string) *httptest.ResponseRecorder {
	t.Helper()
	req := httptest.NewRequest(method, path, nil)
	rec := httptest.NewRecorder()
	newRouter().ServeHTTP(rec, req)
	return rec
}

func TestHelloHandler(t *testing.T) {
	rec := doRequest(t, http.MethodGet, "/")

	if rec.Code != http.StatusOK {
		t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
	}
	if got, want := rec.Body.String(), "Hello, World!"; got != want {
		t.Fatalf("expected body %q, got %q", want, got)
	}
	if got, want := rec.Header().Get("Content-Type"), "text/plain; charset=utf-8"; got != want {
		t.Fatalf("expected content-type %q, got %q", want, got)
	}
}

func TestHelloHandlerNotFound(t *testing.T) {
	rec := doRequest(t, http.MethodGet, "/nonexistent")

	if rec.Code != http.StatusNotFound {
		t.Fatalf("expected status %d, got %d", http.StatusNotFound, rec.Code)
	}
}

func TestHealthzHandler(t *testing.T) {
	rec := doRequest(t, http.MethodGet, "/healthz")

	if rec.Code != http.StatusOK {
		t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
	}
	if got, want := rec.Body.String(), "ok"; got != want {
		t.Fatalf("expected body %q, got %q", want, got)
	}
}

func TestReadyzHandler(t *testing.T) {
	rec := doRequest(t, http.MethodGet, "/readyz")

	if rec.Code != http.StatusOK {
		t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
	}
	if got, want := rec.Body.String(), "ok"; got != want {
		t.Fatalf("expected body %q, got %q", want, got)
	}
}

func TestListenAddr(t *testing.T) {
	t.Setenv("PORT", "")
	if got, want := listenAddr(), ":8080"; got != want {
		t.Fatalf("expected default addr %q, got %q", want, got)
	}

	t.Setenv("PORT", "9090")
	if got, want := listenAddr(), ":9090"; got != want {
		t.Fatalf("expected addr %q, got %q", want, got)
	}
}
