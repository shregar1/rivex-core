// TypeScript definitions for the Rivex Node.js SDK.

export function version(): string;

// Password hashing
export function hashPassword(password: string, algorithm?: string): string;
export function verifyPassword(password: string, hash: string): boolean;

// JWT
export function jwtEncode(payload: string, secret: string, expiresIn?: number): string;
export function jwtDecode(token: string, secret: string, verify?: boolean): string;

// Validation
export function validateEmail(email: string): boolean;
export function validateURL(url: string): boolean;
export function validateIP(ip: string): boolean;
export function validateUUID(uuid: string): boolean;
export function validatePhone(phone: string): boolean;
export function validateNumber(value: number, name: string, options?: NumberValidationOptions): string | null;
export function validateString(value: string, name: string, options?: StringValidationOptions): string | null;

export interface NumberValidationOptions {
  min?: number;
  max?: number;
  required?: boolean;
}

export interface StringValidationOptions {
  minLength?: number;
  maxLength?: number;
  pattern?: string;
  required?: boolean;
}

// Text utilities
export function slugify(text: string, separator?: string): string;
export function escapeHtml(text: string): string;
export function truncate(text: string, maxLength: number): string;

// Encoding
export function b64Encode(data: Buffer): string;
export function b64Decode(data: string): Buffer;
export function hexEncode(data: Buffer): string;
export function hexDecode(data: string): Buffer;

// Crypto
export function sha256(data: string): string;
export function sha512(data: string): string;
export function hmacSHA256(key: string, msg: string): string;
export function hmacSHA512(key: string, msg: string): string;
export function md5Hex(data: string): string;
export function randomBytes(length: number): Buffer;
export function randomToken(length?: number): string;

// UUID
export function generateUUID(): string;

// Date/Time
export function nowISO(): string;
export function parseISO8601(input: string): number;
export function formatISO8601(timestamp: number): string;

// HTTP utilities
export function parseCookies(header: string): Record<string, string>;
export function buildSetCookie(name: string, value: string, options?: SetCookieOptions): string;
export function parseAccept(header: string): AcceptEntry[];
export function bestMatch(header: string, available: string[]): string | null;
export function formatSSEEvent(data: string, event?: string, id?: string, retry?: number): string;
export function mimeFromPath(path: string): string;
export function extractClientIP(headers: Record<string, string>, remoteAddr?: string): string;

export interface SetCookieOptions {
  path?: string;
  maxAge?: number;
  secure?: boolean;
  httpOnly?: boolean;
  sameSite?: 'Strict' | 'Lax' | 'None';
  domain?: string;
}

export interface AcceptEntry {
  value: string;
  quality: number;
  params: Record<string, string>;
}

// WebSocket
export function wsEncodeText(data: string): Buffer;
export function wsEncodeBinary(data: Buffer): Buffer;
export function wsDecodeFrame(data: Buffer): WsFrameResult | null;

export interface WsFrameResult {
  opcode: number;
  payload: Buffer;
  mask: boolean;
  fin: boolean;
}

// Server
export class RivexServer {
  constructor();
  addRoute(method: string, path: string, handler: (req: RequestData) => ResponseData, statusCode?: number): void;
  run(host?: string, port?: number): Promise<void>;
}

export interface RequestData {
  method: string;
  path: string;
  queryString: string;
  body: Buffer;
  headers: Record<string, string>;
}

export interface ResponseData {
  status: number;
  body: string;
  headers?: Record<string, string>;
}

// HTML rendering
export function renderDocsHTML(title: string, openapiUrl: string, logo?: string, description?: string, favicon?: string): string;
export function renderRedocHTML(title: string, openapiUrl: string, favicon?: string): string;
