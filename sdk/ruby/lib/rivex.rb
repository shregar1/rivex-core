# Rivex Ruby SDK — wraps librivex_ffi via FFI.
#
# Usage:
#   require 'rivex'
#   hash = Rivex.hash_password('my-password')
#   token = Rivex.jwt_encode('{"sub":"123"}', 'secret', 3600)

require 'ffi'

module Rivex
  extend FFI::Library

  # Load the native library (searches LD_LIBRARY_PATH, RPATH, etc.)
  ffi_lib_flags :now, :global
  begin
    ffi_lib 'rivex_ffi'
  rescue LoadError
    # Try common locations
    ['librivex_ffi.so', 'librivex_ffi.dylib', 'rivex_ffi.dll'].each do |lib|
      begin
        ffi_lib lib
        break
      rescue LoadError
        next
      end
    end
  end

  # ── Callbacks ─────────────────────────────────────────────────────
  callback :rivex_route_callback, [:pointer, :pointer], :int

  # ── Server ────────────────────────────────────────────────────────
  attach_function :rivex_server_new, [], :pointer
  attach_function :rivex_server_free, [:pointer], :void
  attach_function :rivex_server_add_route, [:pointer, :string, :string, :rivex_route_callback, :pointer, :int], :int
  attach_function :rivex_server_run, [:pointer, :string, :int], :int
  attach_function :rivex_server_stop, [:pointer], :void

  # ── Version ───────────────────────────────────────────────────────
  attach_function :rivex_version, [], :string

  # ── Password hashing ──────────────────────────────────────────────
  attach_function :rivex_hash_password, [:string, :string], :string
  attach_function :rivex_verify_password, [:string, :string], :int

  # ── JWT ───────────────────────────────────────────────────────────
  attach_function :rivex_jwt_encode, [:string, :string, :long], :string
  attach_function :rivex_jwt_decode, [:string, :string, :int], :string

  # ── Crypto ────────────────────────────────────────────────────────
  attach_function :rivex_sha256, [:string, :size_t], :string
  attach_function :rivex_sha512, [:string, :size_t], :string
  attach_function :rivex_hmac_sha256, [:string, :size_t, :string, :size_t], :string
  attach_function :rivex_hmac_sha512, [:string, :size_t, :string, :size_t], :string
  attach_function :rivex_md5_hex, [:string, :size_t], :string
  attach_function :rivex_random_bytes, [:int], :pointer
  attach_function :rivex_random_token, [:int], :string

  # ── Validation ────────────────────────────────────────────────────
  attach_function :rivex_validate_email, [:string], :int
  attach_function :rivex_validate_url, [:string], :int
  attach_function :rivex_validate_ip, [:string], :int
  attach_function :rivex_validate_uuid, [:string], :int

  # ── Text ──────────────────────────────────────────────────────────
  attach_function :rivex_slugify, [:string, :string], :string
  attach_function :rivex_escape_html, [:string], :string

  # ── Encoding ──────────────────────────────────────────────────────
  attach_function :rivex_b64_encode, [:pointer, :size_t], :string
  attach_function :rivex_b64_decode, [:string, :pointer], :pointer

  # ── UUID ──────────────────────────────────────────────────────────
  attach_function :rivex_generate_uuid, [], :string

  # ── Date/Time ─────────────────────────────────────────────────────
  attach_function :rivex_now_iso, [], :string

  # ── Cookies ───────────────────────────────────────────────────────
  attach_function :rivex_parse_cookies, [:string], :string
  attach_function :rivex_build_set_cookie, [:string, :string, :string, :long, :int, :int], :string

  # ── SSE ───────────────────────────────────────────────────────────
  attach_function :rivex_format_sse_event, [:string, :string, :string, :int], :string

  # ── Cache ─────────────────────────────────────────────────────────
  attach_function :rivex_cache_new, [:size_t, :long], :pointer
  attach_function :rivex_cache_free, [:pointer], :void
  attach_function :rivex_cache_set, [:pointer, :string, :string, :long], :void
  attach_function :rivex_cache_get, [:pointer, :string], :string
  attach_function :rivex_cache_delete, [:pointer, :string], :int
  attach_function :rivex_cache_clear, [:pointer], :void
  attach_function :rivex_cache_len, [:pointer], :size_t

  # ── High-level wrappers ───────────────────────────────────────────

  class << self
    def hash_password(password, algorithm = 'bcrypt')
      rivex_hash_password(password, algorithm)
    end

    def verify_password(password, hash)
      rivex_verify_password(password, hash) == 1
    end

    def jwt_encode(payload, secret, expires_in = 3600)
      rivex_jwt_encode(payload.is_a?(String) ? payload : payload.to_json, secret, expires_in)
    end

    def jwt_decode(token, secret, verify = true)
      rivex_jwt_decode(token, secret, verify ? 1 : 0)
    end

    def validate_email(email)
      rivex_validate_email(email) == 1
    end

    def validate_url(url)
      rivex_validate_url(url) == 1
    end

    def slugify(text, separator = '-')
      rivex_slugify(text, separator)
    end

    def escape_html(text)
      rivex_escape_html(text)
    end

    def sha256(data)
      rivex_sha256(data, data.bytesize)
    end

    def generate_uuid
      rivex_generate_uuid
    end

    def now_iso
      rivex_now_iso
    end

    def random_token(length = 32)
      rivex_random_token(length)
    end

    def version
      rivex_version
    end

    def cache(max_size = 1000, ttl = 300)
      Cache.new(max_size, ttl)
    end

    def format_sse_event(data, event: nil, id: nil, retry: nil)
      rivex_format_sse_event(data, event.to_s, id.to_s, retry.to_i)
    end
  end

  # ── Cache class ───────────────────────────────────────────────────

  class Cache
    def initialize(max_size, ttl)
      @inner = Rivex.rivex_cache_new(max_size, ttl)
    end

    def set(key, value, ttl = nil)
      Rivex.rivex_cache_set(@inner, key, value, ttl || 300)
    end

    def get(key)
      Rivex.rivex_cache_get(@inner, key)
    end

    def delete(key)
      Rivex.rivex_cache_delete(@inner, key) == 1
    end

    def clear
      Rivex.rivex_cache_clear(@inner)
    end

    def length
      Rivex.rivex_cache_len(@inner)
    end

    def free
      Rivex.rivex_cache_free(@inner)
    end
  end
end
