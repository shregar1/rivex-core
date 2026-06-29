# Rivex Ruby SDK — smoke tests.
# Run with: ruby test_rivex.rb

$stdout.sync = true

begin
  require_relative 'lib/rivex'
rescue LoadError => e
  puts "SKIP: Native library not found: #{e.message}"
  puts "Build with: cargo build --release -p rivex-ffi"
  exit 0
end

passed = 0
failed = 0

def test(name)
  begin
    yield
    passed += 1
    puts "  PASS: #{name}"
  rescue => e
    failed += 1
    puts "  FAIL: #{name}: #{e.message}"
  end
end

puts "\nRivex Ruby SDK Tests\n"

test('version returns a string') do
  v = Rivex.version
  raise 'version empty' if v.nil? || v.empty?
end

test('hash_password and verify_password round-trip') do
  hash = Rivex.hash_password('hello123')
  raise 'hash empty' if hash.nil? || hash.empty?
  raise 'verify should pass' unless Rivex.verify_password('hello123', hash)
  raise 'verify should fail' if Rivex.verify_password('wrong', hash)
end

test('jwt_encode and jwt_decode round-trip') do
  payload = '{"sub":"123","name":"Test"}'
  token = Rivex.jwt_encode(payload, 'secret-key', 3600)
  raise 'token must have 3 parts' unless token.split('.').length == 3
  decoded = Rivex.jwt_decode(token, 'secret-key', true)
  raise 'decoded must include Test' unless decoded.include?('Test')
end

test('validate_email') do
  raise 'valid email should pass' unless Rivex.validate_email('test@example.com')
  raise 'invalid email should fail' if Rivex.validate_email('not-email')
end

test('validate_url') do
  raise 'valid URL should pass' unless Rivex.validate_url('https://example.com')
  raise 'empty URL should fail' if Rivex.validate_url('')
end

test('slugify') do
  result = Rivex.slugify('Hello World!')
  raise "expected 'hello-world', got '#{result}'" unless result == 'hello-world'
end

test('escape_html') do
  result = Rivex.escape_html('<script>alert(1)</script>')
  raise "expected escaped HTML" unless result.include?('&lt;')
end

test('sha256') do
  hash = Rivex.sha256('hello')
  raise "sha256 must be 64 hex chars" unless hash.length == 64 && hash.match?(/\A[0-9a-f]+\z/)
end

test('generate_uuid') do
  u1 = Rivex.generate_uuid
  u2 = Rivex.generate_uuid
  raise 'UUIDs should be unique' if u1 == u2
  raise 'UUID should not be empty' if u1.empty?
end

test('now_iso returns ISO8601') do
  iso = Rivex.now_iso
  raise "expected ISO8601, got #{iso}" unless iso.include?('T') && iso.include?('Z')
end

test('random_token') do
  token = Rivex.random_token(32)
  raise "expected 32 chars, got #{token.length}" unless token.length == 32
end

test('format_sse_event') do
  sse = Rivex.format_sse_event('hello', event: 'message')
  raise "expected data: hello" unless sse.include?('data: hello')
  raise "expected event: message" unless sse.include?('event: message')
end

puts "\nResults: #{passed} passed, #{failed} failed\n"
exit(failed > 0 ? 1 : 0)
