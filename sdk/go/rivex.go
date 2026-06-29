// Package rivex provides Go bindings for the Rivex Rust HTTP engine.
//
// This package wraps the C ABI library (librivex_ffi) via cgo, exposing
// high-performance HTTP serving, WebSocket handling, password hashing,
// JWT, caching, and validation — all backed by Rust.
//
// Usage:
//
//	import "github.com/rivex-dev/rivex-go"
//
//	server := rivex.NewServer()
//	server.AddRoute("GET", "/hello", func(req rivex.Request) rivex.Response {
//	    return rivex.JSON(200, map[string]string{"message": "Hello from Rivex!"})
//	})
//	server.Run("0.0.0.0:8080")
package rivex

/*
#cgo LDFLAGS: -L. -lrivex_ffi -lpthread -ldl -lm
#cgo darwin LDFLAGS: -framework Security -framework CoreFoundation
#include <stdlib.h>
#include "rivex.h"
*/
import "C"
import (
	"fmt"
	"sync"
	"unsafe"
)

// Server is a Rivex HTTP server backed by the Rust async engine.
type Server struct {
	inner  *C.RivexServerInner
	mu     sync.Mutex
	routes []route
}

type route struct {
	method string
	path   string
}

// NewServer creates a new Rivex server instance.
func NewServer() *Server {
	return &Server{
		inner: C.rivex_server_new(),
	}
}

// AddRoute registers an HTTP handler at the given method and path.
// The callback receives a JSON request body string and returns a JSON response.
func (s *Server) AddRoute(method, path string, handler func(string) string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	cmethod := C.CString(method)
	cpath := C.CString(path)

	// cgo callback trampoline
	cb := func(reqData *C.RivexRequestData, userData unsafe.Pointer) C.int {
		body := C.GoString(reqData.body)
		resp := handler(body)
		cresp := C.CString(resp)
		C.rivex_response_data_free(unsafe.Pointer(reqData))
		C.free(unsafe.Pointer(cresp))
		return 0
	}

	ret := C.rivex_server_add_route(
		s.inner,
		cmethod,
		cpath,
		(C.RivexRouteCallback)(C.long(uintptr(unsafe.Pointer(&cb)))),
		nil,
		C.int(200),
	)
	C.free(unsafe.Pointer(cmethod))
	C.free(unsafe.Pointer(cpath))

	if ret != 0 {
		return fmt.Errorf("rivex: failed to add route %s %s", method, path)
	}
	s.routes = append(s.routes, route{method, path})
	return nil
}

// Run starts the server on the given address (e.g. "0.0.0.0:8080").
// This is a blocking call.
func (s *Server) Run(addr string) error {
	chost := C.CString(addr)
	defer C.free(unsafe.Pointer(chost))

	ret := C.rivex_server_run(s.inner, chost, C.int(8080))
	if ret != 0 {
		return fmt.Errorf("rivex: server exited with code %d", ret)
	}
	return nil
}

// Stop gracefully shuts down the server.
func (s *Server) Stop() {
	C.rivex_server_stop(s.inner)
}

// Free releases the server resources. Call after Stop().
func (s *Server) Free() {
	C.rivex_server_free(s.inner)
}

// ── Standalone utilities ────────────────────────────────────────────

// Version returns the Rivex engine version string.
func Version() string {
	return C.GoString(C.rivex_version())
}

// HashPassword hashes a password using bcrypt (cost=12).
func HashPassword(password string) string {
	cpwd := C.CString(password)
	defer C.free(unsafe.Pointer(cpwd))
	return C.GoString(C.rivex_hash_password(cpwd, C.CString("bcrypt")))
}

// VerifyPassword verifies a password against a bcrypt hash.
func VerifyPassword(password, hash string) bool {
	cpwd := C.CString(password)
	chash := C.CString(hash)
	defer C.free(unsafe.Pointer(cpwd))
	defer C.free(unsafe.Pointer(chash))
	return C.rivex_verify_password(cpwd, chash) == 1
}

// JWTEncode creates a signed JWT token.
func JWTEncode(payloadJSON, secret string, expiresIn int64) string {
	cpayload := C.CString(payloadJSON)
	csecret := C.CString(secret)
	defer C.free(unsafe.Pointer(cpayload))
	defer C.free(unsafe.Pointer(csecret))
	return C.GoString(C.rivex_jwt_encode(cpayload, csecret, C.long(expiresIn)))
}

// JWTDecode verifies and decodes a JWT token.
func JWTDecode(token, secret string, verify bool) string {
	ctoken := C.CString(token)
	csecret := C.CString(secret)
	defer C.free(unsafe.Pointer(ctoken))
	defer C.free(unsafe.Pointer(csecret))
	v := 0
	if verify {
		v = 1
	}
	return C.GoString(C.rivex_jwt_decode(ctoken, csecret, C.int(v)))
}

// ValidateEmail checks if an email address is valid.
func ValidateEmail(email string) bool {
	cemail := C.CString(email)
	defer C.free(unsafe.Pointer(cemail))
	return C.rivex_validate_email(cemail) == 1
}

// ValidateURL checks if a URL string is valid.
func ValidateURL(url string) bool {
	curl := C.CString(url)
	defer C.free(unsafe.Pointer(curl))
	return C.rivex_validate_url(curl) == 1
}

// Slugify converts a string to a URL-safe slug.
func Slugify(text, separator string) string {
	ctext := C.CString(text)
	csep := C.CString(separator)
	defer C.free(unsafe.Pointer(ctext))
	defer C.free(unsafe.Pointer(csep))
	return C.GoString(C.rivex_slugify(ctext, csep))
}

// ── Cache ────────────────────────────────────────────────────────────

// Cache is a concurrent LRU+TTL cache backed by Rust.
type Cache struct {
	inner *C.RivexCache
}

// NewCache creates a new cache with max size and default TTL (seconds).
func NewCache(maxSize int, ttlSeconds int64) *Cache {
	return &Cache{
		inner: C.rivex_cache_new(C.size_t(maxSize), C.long(ttlSeconds)),
	}
}

func (c *Cache) Set(key, value string, ttlSeconds int64) {
	ckey := C.CString(key)
	cval := C.CString(value)
	defer C.free(unsafe.Pointer(ckey))
	defer C.free(unsafe.Pointer(cval))
	C.rivex_cache_set(c.inner, ckey, cval, C.long(ttlSeconds))
}

func (c *Cache) Get(key string) (string, bool) {
	ckey := C.CString(key)
	defer C.free(unsafe.Pointer(ckey))
	result := C.rivex_cache_get(c.inner, ckey)
	if result == nil {
		return "", false
	}
	defer C.rivex_string_free(result)
	return C.GoString(result), true
}

func (c *Cache) Delete(key string) bool {
	ckey := C.CString(key)
	defer C.free(unsafe.Pointer(ckey))
	return C.rivex_cache_delete(c.inner, ckey) == 1
}

func (c *Cache) Clear() {
	C.rivex_cache_clear(c.inner)
}

func (c *Cache) Len() int {
	return int(C.rivex_cache_len(c.inner))
}

func (c *Cache) Free() {
	C.rivex_cache_free(c.inner)
}

// ── Base64 ──────────────────────────────────────────────────────────

func B64Encode(data []byte) string {
	if len(data) == 0 {
		return ""
	}
	result := C.rivex_b64_encode(unsafe.Pointer(&data[0]), C.size_t(len(data)))
	defer C.rivex_string_free(result)
	return C.GoString(result)
}

func B64Decode(data string) ([]byte, error) {
	cdata := C.CString(data)
	defer C.free(unsafe.Pointer(cdata))
	var outLen C.size_t
	result := C.rivex_b64_decode(cdata, &outLen)
	if result == nil {
		return nil, fmt.Errorf("rivex: base64 decode failed")
	}
	defer C.rivex_bytes_free(unsafe.Pointer(result), outLen)
	return C.GoBytes(unsafe.Pointer(result), C.int(outLen)), nil
}

// ── SHA / HMAC ───────────────────────────────────────────────────────

func SHA256(data string) string {
	cdata := C.CString(data)
	defer C.free(unsafe.Pointer(cdata))
	return C.GoString(C.rivex_sha256(cdata, C.size_t(len(data))))
}

func HMACSHA256(key, msg string) string {
	ckey := C.CString(key)
	cmsg := C.CString(msg)
	defer C.free(unsafe.Pointer(ckey))
	defer C.free(unsafe.Pointer(cmsg))
	return C.GoString(C.rivex_hmac_sha256(ckey, C.size_t(len(key)), cmsg, C.size_t(len(msg))))
}

// ── UUID ─────────────────────────────────────────────────────────────

func GenerateUUID() string {
	return C.GoString(C.rivex_generate_uuid())
}

// ── SSE ──────────────────────────────────────────────────────────────

func FormatSSEEvent(data, event, id string, retry int) string {
	cdata := C.CString(data)
	cevent := C.CString(event)
	cid := C.CString(id)
	defer C.free(unsafe.Pointer(cdata))
	defer C.free(unsafe.Pointer(cevent))
	defer C.free(unsafe.Pointer(cid))
	return C.GoString(C.rivex_format_sse_event(cdata, cevent, cid, C.int(retry)))
}
