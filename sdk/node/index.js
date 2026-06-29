// Rivex Node.js SDK — wraps the native `rivex` NAPI addon.
// The compiled .node binary is loaded from the platform-specific path.
//
// Usage:
//   const rivex = require('rivex');
//   const hash = rivex.hashPassword('my-password');
//   const valid = rivex.validateEmail('test@example.com');

const { existsSync, createReadStream } = require('fs');
const { join } = require('path');

function loadNative() {
  const triples = {
    'darwin-x64': 'rivex.darwin-x64.node',
    'darwin-arm64': 'rivex.darwin-arm64.node',
    'linux-x64-gnu': 'rivex.linux-x64-gnu.node',
    'linux-arm64-gnu': 'rivex.linux-arm64-gnu.node',
    'win32-x64-msvc': 'rivex.win32-x64-msvc.node',
  };

  const platform = process.platform;
  const arch = process.arch;
  const key = platform === 'win32' ? 'win32-x64-msvc'
    : platform === 'darwin' ? `darwin-${arch}`
    : `linux-${arch}-gnu`;

  const filename = triples[key];
  if (!filename) {
    throw new Error(`Unsupported platform: ${platform}-${arch}`);
  }

  const localPath = join(__dirname, filename);
  if (existsSync(localPath)) {
    return require(localPath);
  }

  // Fall back to the napi-rs build output path
  const buildPath = join(__dirname, '..', '..', 'crates', 'rivex-napi', filename);
  if (existsSync(buildPath)) {
    return require(buildPath);
  }

  // Try loading from the napi-rs build artifacts
  const artifactsPath = join(__dirname, '..', '..', 'crates', 'rivex-napi', 'rivex.' +
    (platform === 'win32' ? 'win32' : platform) + '-' + arch + '.node');
  if (existsSync(artifactsPath)) {
    return require(artifactsPath);
  }

  throw new Error(
    `Cannot find native addon for ${platform}-${arch}. ` +
    `Run: cd crates/rivex-napi && napi build --release`
  );
}

const native = loadNative();

// ── Re-export all native functions ──────────────────────────────────

module.exports = {
  version: native.version,

  // Password hashing
  hashPassword: native.hashPassword,
  verifyPassword: native.verifyPassword,

  // JWT
  jwtEncode: native.jwtEncode,
  jwtDecode: native.jwtDecode,

  // Validation
  validateEmail: native.validateEmail,
  validateURL: native.validateURL,
  validateIP: native.validateIP,
  validateUUID: native.validateUUID,
  validatePhone: native.validatePhone,
  validateNumber: native.validateNumber,
  validateString: native.validateString,

  // Text utilities
  slugify: native.slugify,
  escapeHtml: native.escapeHtml,
  truncate: native.truncate,

  // Encoding
  b64Encode: native.b64Encode,
  b64Decode: native.b64Decode,
  hexEncode: native.hexEncode,
  hexDecode: native.hexDecode,

  // Crypto
  sha256: native.sha256,
  sha512: native.sha512,
  hmacSHA256: native.hmacSHA256,
  hmacSHA512: native.hmacSHA512,
  md5Hex: native.md5Hex,
  randomBytes: native.randomBytes,
  randomToken: native.randomToken,

  // UUID
  generateUUID: native.generateUUID,

  // Date/Time
  nowISO: native.nowISO,
  parseISO8601: native.parseISO8601,
  formatISO8601: native.formatISO8601,

  // HTTP utilities
  parseCookies: native.parseCookies,
  buildSetCookie: native.buildSetCookie,
  parseAccept: native.parseAccept,
  bestMatch: native.bestMatch,
  formatSSEEvent: native.formatSSEEvent,
  mimeFromPath: native.mimeFromPath,
  extractClientIP: native.extractClientIP,

  // WebSocket
  wsEncodeText: native.wsEncodeText,
  wsEncodeBinary: native.wsEncodeBinary,
  wsDecodeFrame: native.wsDecodeFrame,

  // Server
  RivexServer: native.RivexServer,

  // HTML rendering
  renderDocsHTML: native.renderDocsHTML,
  renderRedocHTML: native.renderRedocHTML,
};
