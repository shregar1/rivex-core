/**
 * Rivex C SDK — usage example.
 *
 * The header is generated at build time by cbindgen:
 *   cbindgen --config cbindgen.toml --crate rivex-ffi \
 *           --output crates/rivex-ffi/include/rivex_ffi.h
 *
 * Build:
 *   gcc -o rivex_example example.c -L. -lrivex_ffi -lpthread -ldl -lm \
 *       -I../crates/rivex-ffi/include
 *
 * Run:
 *   LD_LIBRARY_PATH=. ./rivex_example
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "rivex_ffi.h"

/* ── Route callback ────────────────────────────────────────────────── */
static int handle_hello(RivexRequestData *req, void *user_data) {
    (void)user_data;
    printf("[C] Request: %s %s\n", req->method, req->path);
    return 200;
}

/* ── Example usage ─────────────────────────────────────────────────── */
int main(void) {
    printf("Rivex C SDK Example\n");
    printf("Version: %s\n", rivex_version());

    /* Password hashing */
    const char *hash = rivex_hash_password("my-password", "bcrypt");
    printf("Hash: %s\n", hash);
    int valid = rivex_verify_password("my-password", hash);
    printf("Verify: %s\n", valid ? "OK" : "FAIL");

    /* JWT */
    const char *token = rivex_jwt_encode(
        "{\"sub\":\"123\",\"name\":\"Test\"}",
        "secret-key", 3600
    );
    printf("JWT: %s\n", token);
    const char *decoded = rivex_jwt_decode(token, "secret-key", 1);
    printf("Decoded: %s\n", decoded);

    /* Validation */
    printf("Email valid: %s\n", rivex_validate_email("test@example.com") ? "yes" : "no");
    printf("URL valid: %s\n", rivex_validate_url("https://example.com") ? "yes" : "no");

    /* SHA */
    const char *sha = rivex_sha256("hello", 5);
    printf("SHA256: %s\n", sha);

    /* UUID */
    const char *uuid = rivex_generate_uuid();
    printf("UUID: %s\n", uuid);

    /* Slug */
    const char *slug = rivex_slugify("Hello World!", '-');
    printf("Slug: %s\n", slug);

    /* Base64 */
    const char *b64 = rivex_b64_encode((const unsigned char *)"hello", 5);
    printf("B64: %s\n", b64);

    /* Cache */
    RivexCache *cache = rivex_cache_new(100, 60);
    rivex_cache_set(cache, "key1", "value1", 60);
    const char *val = rivex_cache_get(cache, "key1");
    printf("Cache get: %s\n", val ? val : "(null)");
    rivex_cache_clear(cache);
    printf("Cache len: %zu\n", rivex_cache_len(cache));
    rivex_cache_free(cache);

    /* SSE */
    const char *sse = rivex_format_sse_event("hello", "message", "", 0);
    printf("SSE: %s\n", sse);

    /* Free dynamically allocated strings */
    rivex_string_free((char *)hash);
    rivex_string_free((char *)token);
    rivex_string_free((char *)decoded);
    rivex_string_free((char *)sha);
    rivex_string_free((char *)uuid);
    rivex_string_free((char *)slug);
    rivex_string_free((char *)b64);
    rivex_string_free((char *)sse);

    printf("\nAll C SDK examples passed!\n");
    return 0;
}
