package rivex

import (
	"testing"
)

func TestVersion(t *testing.T) {
	v := Version()
	if v == "" {
		t.Fatal("version should not be empty")
	}
}

func TestHashPassword(t *testing.T) {
	hash := HashPassword("hello123")
	if hash == "" {
		t.Fatal("hash should not be empty")
	}
	if !VerifyPassword("hello123", hash) {
		t.Fatal("password verification should pass")
	}
	if VerifyPassword("wrong", hash) {
		t.Fatal("password verification should fail")
	}
}

func TestJWT(t *testing.T) {
	payload := `{"sub":"123","name":"Test"}`
	secret := "my-secret-key"
	token := JWTEncode(payload, secret, 3600)
	if token == "" {
		t.Fatal("token should not be empty")
	}
	decoded := JWTDecode(token, secret, true)
	if decoded == "" {
		t.Fatal("decoded token should not be empty")
	}
}

func TestValidateEmail(t *testing.T) {
	if !ValidateEmail("test@example.com") {
		t.Fatal("valid email should pass")
	}
	if ValidateEmail("not-an-email") {
		t.Fatal("invalid email should fail")
	}
}

func TestValidateURL(t *testing.T) {
	if !ValidateURL("https://example.com") {
		t.Fatal("valid URL should pass")
	}
	if ValidateURL("") {
		t.Fatal("empty URL should fail")
	}
}

func TestSlugify(t *testing.T) {
	result := Slugify("Hello World!", "-")
	if result != "hello-world" {
		t.Fatalf("expected 'hello-world', got '%s'", result)
	}
}

func TestB64(t *testing.T) {
	encoded := B64Encode([]byte("hello"))
	decoded, err := B64Decode(encoded)
	if err != nil {
		t.Fatal(err)
	}
	if string(decoded) != "hello" {
		t.Fatalf("expected 'hello', got '%s'", string(decoded))
	}
}

func TestSHA256(t *testing.T) {
	h := SHA256("hello")
	if h == "" {
		t.Fatal("SHA256 should not be empty")
	}
}

func TestHMACSHA256(t *testing.T) {
	h := HMACSHA256("key", "message")
	if h == "" {
		t.Fatal("HMAC should not be empty")
	}
}

func TestCache(t *testing.T) {
	c := NewCache(100, 60)
	defer c.Free()
	c.Set("key1", "value1", 60)
	val, ok := c.Get("key1")
	if !ok || val != "value1" {
		t.Fatalf("expected 'value1', got '%s' (ok=%v)", val, ok)
	}
	c.Delete("key1")
	_, ok = c.Get("key1")
	if ok {
		t.Fatal("key should be deleted")
	}
	c.Set("a", "1", 60)
	c.Set("b", "2", 60)
	if c.Len() != 2 {
		t.Fatalf("expected len 2, got %d", c.Len())
	}
	c.Clear()
	if c.Len() != 0 {
		t.Fatalf("expected len 0 after clear, got %d", c.Len())
	}
}

func TestGenerateUUID(t *testing.T) {
	u1 := GenerateUUID()
	u2 := GenerateUUID()
	if u1 == "" || u2 == "" {
		t.Fatal("UUID should not be empty")
	}
	if u1 == u2 {
		t.Fatal("UUIDs should be unique")
	}
}

func TestFormatSSEEvent(t *testing.T) {
	result := FormatSSEEvent("hello", "message", "", 0)
	if result == "" {
		t.Fatal("SSE event should not be empty")
	}
}
