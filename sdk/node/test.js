// Rivex Node.js SDK — basic smoke tests.
// Run with: node test.js

const assert = require('assert');

let rivex;
try {
  rivex = require('./index.js');
} catch (e) {
  console.log('SKIP: Native addon not built. Run: cd crates/rivex-napi && napi build --release');
  process.exit(0);
}

let passed = 0;
let failed = 0;

function test(name, fn) {
  try {
    fn();
    passed++;
    console.log(`  PASS: ${name}`);
  } catch (e) {
    failed++;
    console.log(`  FAIL: ${name}: ${e.message}`);
  }
}

console.log('\nRivex Node.js SDK Tests\n');

test('version() returns a string', () => {
  const v = rivex.version();
  assert(typeof v === 'string' && v.length > 0);
});

test('hashPassword/verifyPassword round-trip', () => {
  const hash = rivex.hashPassword('hello123');
  assert(typeof hash === 'string' && hash.length > 0);
  assert(rivex.verifyPassword('hello123', hash) === true);
  assert(rivex.verifyPassword('wrong', hash) === false);
});

test('jwtEncode/jwtDecode round-trip', () => {
  const payload = JSON.stringify({ sub: '123', name: 'Test' });
  const token = rivex.jwtEncode(payload, 'secret-key', 3600);
  assert(typeof token === 'string' && token.split('.').length === 3);
  const decoded = rivex.jwtDecode(token, 'secret-key', true);
  assert(typeof decoded === 'string' && decoded.includes('Test'));
});

test('validateEmail', () => {
  assert(rivex.validateEmail('test@example.com') === true);
  assert(rivex.validateEmail('invalid') === false);
});

test('validateURL', () => {
  assert(rivex.validateURL('https://example.com') === true);
  assert(rivex.validateURL('') === false);
});

test('slugify', () => {
  assert(rivex.slugify('Hello World!', '-') === 'hello-world');
});

test('escapeHtml', () => {
  assert(rivex.escapeHtml('<script>') === '&lt;script&gt;');
});

test('b64Encode/b64Decode round-trip', () => {
  const buf = Buffer.from('hello world');
  const encoded = rivex.b64Encode(buf);
  const decoded = rivex.b64Decode(encoded);
  assert(decoded.equals(buf));
});

test('sha256', () => {
  const hash = rivex.sha256('hello');
  assert(typeof hash === 'string' && hash.length === 64);
});

test('generateUUID', () => {
  const u1 = rivex.generateUUID();
  const u2 = rivex.generateUUID();
  assert(u1 !== u2);
  assert(u1.length > 0);
});

test('nowISO', () => {
  const iso = rivex.nowISO();
  assert(iso.includes('T') && iso.includes('Z'));
});

test('randomBytes', () => {
  const buf = rivex.randomBytes(32);
  assert(buf.length === 32);
});

test('randomToken', () => {
  const token = rivex.randomToken(32);
  assert(typeof token === 'string' && token.length === 32);
});

test('parseCookies', () => {
  const cookies = rivex.parseCookies('foo=bar; baz=qux');
  assert(cookies.foo === 'bar');
  assert(cookies.baz === 'qux');
});

test('buildSetCookie', () => {
  const cookie = rivex.buildSetCookie('session', 'abc123', {
    path: '/',
    maxAge: 3600,
    secure: true,
    httpOnly: true,
  });
  assert(cookie.includes('session=abc123'));
  assert(cookie.includes('Secure'));
  assert(cookie.includes('HttpOnly'));
});

test('parseAccept', () => {
  const entries = rivex.parseAccept('text/html, application/json;q=0.9');
  assert(Array.isArray(entries) && entries.length >= 2);
});

test('bestMatch', () => {
  const match = rivex.bestMatch('text/html', ['text/plain', 'text/html', 'application/json']);
  assert(match === 'text/html');
});

test('formatSSEEvent', () => {
  const sse = rivex.formatSSEEvent('hello', 'message', '', 0);
  assert(sse.includes('data: hello'));
  assert(sse.includes('event: message'));
});

test('mimeFromPath', () => {
  assert(rivex.mimeFromPath('style.css') === 'text/css');
  assert(rivex.mimeFromPath('index.html') === 'text/html');
});

test('extractClientIP', () => {
  const ip = rivex.extractClientIP({ 'x-forwarded-for': '1.2.3.4' }, '127.0.0.1');
  assert(ip === '1.2.3.4');
});

test('wsEncodeText', () => {
  const frame = rivex.wsEncodeText('hello');
  assert(Buffer.isBuffer(frame));
});

test('wsDecodeFrame', () => {
  const frame = rivex.wsEncodeText('hello');
  const decoded = rivex.wsDecodeFrame(frame);
  assert(decoded !== null);
  assert(decoded.opcode === 1);
});

console.log(`\nResults: ${passed} passed, ${failed} failed\n`);
process.exit(failed > 0 ? 1 : 0);
