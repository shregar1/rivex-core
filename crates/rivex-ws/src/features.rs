use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// MessageSizeValidator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct MessageSizeValidator {
    max_text_bytes: usize,
    max_binary_bytes: usize,
}

impl Default for MessageSizeValidator {
    fn default() -> Self {
        Self {
            max_text_bytes: 65536,
            max_binary_bytes: 262144,
        }
    }
}

impl MessageSizeValidator {
    pub fn new(max_text_bytes: usize, max_binary_bytes: usize) -> Self {
        Self {
            max_text_bytes,
            max_binary_bytes,
        }
    }

    pub fn validate_text(&self, data: &str) -> Result<(), String> {
        if data.len() > self.max_text_bytes {
            return Err(format!(
                "text message exceeds {} byte limit",
                self.max_text_bytes
            ));
        }
        Ok(())
    }

    pub fn validate_bytes(&self, data: &[u8]) -> Result<(), String> {
        if data.len() > self.max_binary_bytes {
            return Err(format!(
                "binary message exceeds {} byte limit",
                self.max_binary_bytes
            ));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// OriginValidator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct OriginValidator {
    allowed: Vec<String>,
    allow_missing: bool,
}

impl OriginValidator {
    pub fn new(allowed: Vec<String>, allow_missing: bool) -> Self {
        Self {
            allowed,
            allow_missing,
        }
    }

    pub fn validate(&self, headers: &HashMap<String, String>) -> Result<(), String> {
        let origin = headers
            .get("origin")
            .or_else(|| headers.get("sec-websocket-origin"))
            .or_else(|| headers.get("Origin"));
        match origin {
            None => {
                if self.allow_missing {
                    Ok(())
                } else {
                    Err("missing origin header".to_string())
                }
            }
            Some(o) => {
                if self.allowed.is_empty() || self.allowed.contains(o) {
                    Ok(())
                } else {
                    Err(format!("origin {} not allowed", o))
                }
            }
        }
    }

    pub fn allowed_origins(&self) -> &[String] {
        &self.allowed
    }
}

// ---------------------------------------------------------------------------
// RateLimiter — sliding window per key
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct RateLimiter {
    windows: HashMap<String, Vec<f64>>,
    max_messages: usize,
    window_seconds: f64,
}

impl RateLimiter {
    pub fn new(max_messages: usize, window_seconds: f64) -> Self {
        Self {
            windows: HashMap::new(),
            max_messages,
            window_seconds,
        }
    }

    pub fn check(&mut self, key: &str) -> bool {
        let now = now_secs();
        let cutoff = now - self.window_seconds;
        let history = self.windows.entry(key.to_string()).or_default();
        history.retain(|&t| t > cutoff);
        if history.len() < self.max_messages {
            history.push(now);
            true
        } else {
            false
        }
    }

    pub fn remaining(&self, key: &str) -> usize {
        let now = now_secs();
        let cutoff = now - self.window_seconds;
        match self.windows.get(key) {
            Some(history) => {
                let count = history.iter().filter(|&&t| t > cutoff).count();
                self.max_messages.saturating_sub(count)
            }
            None => self.max_messages,
        }
    }

    pub fn reset(&mut self, key: &str) {
        self.windows.remove(key);
    }

    pub fn clear_all(&mut self) {
        self.windows.clear();
    }
}

fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

// ---------------------------------------------------------------------------
// PresenceTracker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub user_id: String,
    pub connection_id: u64,
    pub meta: String,
    pub joined_at: f64,
}

#[derive(Debug, Clone)]
pub struct PresenceTracker {
    rooms: HashMap<String, HashMap<String, UserInfo>>,
    connections: HashMap<u64, HashSet<String>>,
    idle_timeout: f64,
}

impl PresenceTracker {
    pub fn new(idle_timeout: f64) -> Self {
        Self {
            rooms: HashMap::new(),
            connections: HashMap::new(),
            idle_timeout,
        }
    }

    pub fn track(&mut self, connection_id: u64, room: &str, user_id: &str, meta: &str) {
        let now = now_secs();
        let info = UserInfo {
            user_id: user_id.to_string(),
            connection_id,
            meta: meta.to_string(),
            joined_at: now,
        };
        self.rooms
            .entry(room.to_string())
            .or_default()
            .insert(user_id.to_string(), info);
        self.connections
            .entry(connection_id)
            .or_default()
            .insert(room.to_string());
    }

    pub fn untrack(&mut self, connection_id: u64) -> Vec<String> {
        let rooms = self.connections.remove(&connection_id);
        let mut left_users = Vec::new();
        if let Some(rooms) = rooms {
            for room in &rooms {
                if let Some(users) = self.rooms.get_mut(room) {
                    let to_remove: Vec<String> = users
                        .iter()
                        .filter(|(_, info)| info.connection_id == connection_id)
                        .map(|(uid, _)| uid.clone())
                        .collect();
                    for uid in to_remove {
                        left_users.push(uid.clone());
                        users.remove(&uid);
                    }
                    if users.is_empty() {
                        self.rooms.remove(room);
                    }
                }
            }
        }
        left_users
    }

    pub fn get_room_users(&self, room: &str) -> Vec<&UserInfo> {
        self.rooms
            .get(room)
            .map(|users| users.values().collect())
            .unwrap_or_default()
    }

    pub fn get_user_rooms(&self, user_id: &str) -> Vec<String> {
        self.rooms
            .iter()
            .filter(|(_, users)| users.contains_key(user_id))
            .map(|(room, _)| room.clone())
            .collect()
    }

    pub fn room_count(&self, room: &str) -> usize {
        self.rooms
            .get(room)
            .map(|users| users.len())
            .unwrap_or(0)
    }

    pub fn total_connections(&self) -> usize {
        self.connections.len()
    }

    pub fn active_rooms(&self) -> Vec<String> {
        self.rooms
            .iter()
            .filter(|(_, users)| !users.is_empty())
            .map(|(room, _)| room.clone())
            .collect()
    }

    pub fn cleanup_idle(&mut self) -> Vec<u64> {
        let now = now_secs();
        let stale: Vec<u64> = self
            .connections
            .keys()
            .copied()
            .filter(|cid| {
                self.rooms
                    .values()
                    .flat_map(|users| users.values())
                    .filter(|info| info.connection_id == *cid)
                    .all(|info| now - info.joined_at > self.idle_timeout)
            })
            .collect();
        for &cid in &stale {
            self.untrack(cid);
        }
        stale
    }

    pub fn touch(&mut self, connection_id: u64) {
        let now = now_secs();
        for users in self.rooms.values_mut() {
            for info in users.values_mut() {
                if info.connection_id == connection_id {
                    info.joined_at = now;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// TypingTracker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct TypingTracker {
    last_sent: HashMap<String, f64>,
    throttle_seconds: f64,
}

impl TypingTracker {
    pub fn new(throttle_seconds: f64) -> Self {
        Self {
            last_sent: HashMap::new(),
            throttle_seconds,
        }
    }

    pub fn can_send(&mut self, room: &str, user_id: &str) -> bool {
        let key = format!("{}:{}", room, user_id);
        let now = now_secs();
        if now - self.last_sent.get(&key).copied().unwrap_or(0.0) < self.throttle_seconds {
            return false;
        }
        self.last_sent.insert(key, now);
        true
    }

    pub fn stop(&mut self, room: &str, user_id: &str) {
        let key = format!("{}:{}", room, user_id);
        self.last_sent.remove(&key);
    }

    pub fn is_typing(&self, room: &str, user_id: &str) -> bool {
        let key = format!("{}:{}", room, user_id);
        let now = now_secs();
        self.last_sent
            .get(&key)
            .map(|&t| now - t < self.throttle_seconds * 3.0)
            .unwrap_or(false)
    }
}

// ---------------------------------------------------------------------------
// ReconnectionTracker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct MessageEntry {
    pub seq: u64,
    pub message: String,
    pub ts: f64,
}

#[derive(Debug, Clone)]
pub struct ReconnectionTracker {
    buffers: HashMap<String, Vec<MessageEntry>>,
    seq: HashMap<String, u64>,
    max_deliver: usize,
}

impl ReconnectionTracker {
    pub fn new(max_deliver: usize) -> Self {
        Self {
            buffers: HashMap::new(),
            seq: HashMap::new(),
            max_deliver,
        }
    }

    pub fn create_resume_token(&self, connection_id: &str) -> String {
        format!("resume:{}:{}", connection_id, now_secs() as u64)
    }

    pub fn record_message(&mut self, connection_id: &str, message: &str) -> u64 {
        let seq = self.seq.get(connection_id).copied().unwrap_or(0) + 1;
        self.seq
            .insert(connection_id.to_string(), seq);
        let entry = MessageEntry {
            seq,
            message: message.to_string(),
            ts: now_secs(),
        };
        self.buffers
            .entry(connection_id.to_string())
            .or_default()
            .push(entry);
        // Trim to max_deliver
        if let Some(buf) = self.buffers.get_mut(connection_id) {
            while buf.len() > self.max_deliver {
                buf.remove(0);
            }
        }
        seq
    }

    pub fn get_missed(&self, connection_id: &str, last_seq: u64) -> Vec<&str> {
        self.buffers
            .get(connection_id)
            .map(|buf| {
                buf.iter()
                    .filter(|e| e.seq > last_seq)
                    .map(|e| e.message.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn cleanup(&mut self, connection_id: &str) {
        self.buffers.remove(connection_id);
        self.seq.remove(connection_id);
    }

    pub fn last_seq(&self, connection_id: &str) -> u64 {
        self.seq.get(connection_id).copied().unwrap_or(0)
    }
}

// ---------------------------------------------------------------------------
// MessageAckTracker — delivery guarantees
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct PendingAck {
    pub message: String,
    pub retries: u32,
    pub max_retries: u32,
    pub sent_at: f64,
    pub timeout: f64,
}

#[derive(Debug, Clone)]
pub struct MessageAckTracker {
    pending: HashMap<String, PendingAck>,
    delivered: HashSet<String>,
    max_retries: u32,
    retry_timeout: f64,
}

impl MessageAckTracker {
    pub fn new(max_retries: u32, retry_timeout: f64) -> Self {
        Self {
            pending: HashMap::new(),
            delivered: HashSet::new(),
            max_retries,
            retry_timeout,
        }
    }

    pub fn send(&mut self, msg_id: &str, message: &str) {
        self.pending.insert(
            msg_id.to_string(),
            PendingAck {
                message: message.to_string(),
                retries: 0,
                max_retries: self.max_retries,
                sent_at: now_secs(),
                timeout: self.retry_timeout,
            },
        );
    }

    pub fn ack(&mut self, msg_id: &str) -> Option<String> {
        let entry = self.pending.remove(msg_id);
        self.delivered.insert(msg_id.to_string());
        entry.map(|e| e.message)
    }

    pub fn nack(&mut self, msg_id: &str) -> Option<PendingAck> {
        if let Some(mut entry) = self.pending.remove(msg_id) {
            entry.retries += 1;
            if entry.retries <= entry.max_retries {
                entry.sent_at = now_secs();
                let msg = entry.message.clone();
                self.pending.insert(msg_id.to_string(), entry);
                Some(PendingAck {
                    message: msg,
                    retries: 0,
                    max_retries: self.max_retries,
                    sent_at: 0.0,
                    timeout: 0.0,
                })
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn pending_messages(&self) -> Vec<&str> {
        self.pending.keys().map(|s| s.as_str()).collect()
    }

    pub fn is_delivered(&self, msg_id: &str) -> bool {
        self.delivered.contains(msg_id)
    }

    pub fn check_timeouts(&mut self) -> Vec<String> {
        let now = now_secs();
        let timed_out: Vec<String> = self
            .pending
            .iter()
            .filter(|(_, entry)| now - entry.sent_at > entry.timeout)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &timed_out {
            self.pending.remove(id);
        }
        timed_out
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.delivered.clear();
    }
}

// ---------------------------------------------------------------------------
// BackpressureTracker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct BackpressureTracker {
    pending_counts: HashMap<u64, usize>,
    high_water: usize,
    low_water: usize,
}

impl BackpressureTracker {
    pub fn new(high_water: usize, low_water: usize) -> Self {
        Self {
            pending_counts: HashMap::new(),
            high_water,
            low_water,
        }
    }

    pub fn increment(&mut self, connection_id: u64) -> bool {
        let count = self
            .pending_counts
            .entry(connection_id)
            .and_modify(|c| *c += 1)
            .or_insert(1);
        *count >= self.high_water
    }

    pub fn decrement(&mut self, connection_id: u64) {
        if let Some(count) = self.pending_counts.get_mut(&connection_id) {
            *count = count.saturating_sub(1);
        }
    }

    pub fn is_throttled(&self, connection_id: u64) -> bool {
        self.pending_counts
            .get(&connection_id)
            .map(|&c| c >= self.high_water)
            .unwrap_or(false)
    }

    pub fn can_resume(&self, connection_id: u64) -> bool {
        self.pending_counts
            .get(&connection_id)
            .map(|&c| c <= self.low_water)
            .unwrap_or(true)
    }

    pub fn pending_count(&self, connection_id: u64) -> usize {
        self.pending_counts
            .get(&connection_id)
            .copied()
            .unwrap_or(0)
    }

    pub fn remove(&mut self, connection_id: u64) {
        self.pending_counts.remove(&connection_id);
    }

    pub fn clear_all(&mut self) {
        self.pending_counts.clear();
    }
}

// ---------------------------------------------------------------------------
// SchemaValidator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct SchemaValidator {
    schemas: HashMap<String, serde_json::Value>,
    default_schema: Option<serde_json::Value>,
}

impl SchemaValidator {
    pub fn new() -> Self {
        Self {
            schemas: HashMap::new(),
            default_schema: None,
        }
    }

    pub fn register_schema(&mut self, msg_type: &str, schema: serde_json::Value) {
        self.schemas.insert(msg_type.to_string(), schema);
    }

    pub fn set_default(&mut self, schema: serde_json::Value) {
        self.default_schema = Some(schema);
    }

    pub fn validate(&self, message: &serde_json::Value) -> Result<(), String> {
        let msg_type = message
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let schema = self
            .schemas
            .get(msg_type)
            .or(self.default_schema.as_ref());
        match schema {
            None => Ok(()),
            Some(s) => {
                let compiled = jsonschema::validator_for(s)
                    .map_err(|e| format!("invalid schema: {}", e))?;
                match compiled.validate(message) {
                    Ok(()) => Ok(()),
                    Err(errors) => {
                        let msg = format!("{}", errors);
                        Err(format!("schema validation failed: {}", msg))
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.schemas.clear();
        self.default_schema = None;
    }
}

impl Default for SchemaValidator {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// BinaryCodec
// ---------------------------------------------------------------------------

pub enum CodecType {
    Json,
    MsgPack,
    Raw,
}

impl CodecType {
    pub fn detect(data: &[u8]) -> Self {
        if data.is_empty() {
            return CodecType::Raw;
        }
        // MsgPack first byte detection
        let b = data[0];
        let is_msgpack = (0x80..=0x8F).contains(&b)
            || (0x90..=0x9F).contains(&b)
            || (0xA0..=0xBF).contains(&b)
            || (0xC0..=0xDF).contains(&b)
            || (0xE0..=0xFF).contains(&b);
        if is_msgpack {
            CodecType::MsgPack
        } else if data.starts_with(b"{") || data.starts_with(b"[") {
            CodecType::Json
        } else {
            CodecType::Raw
        }
    }
}

pub fn codec_encode(data: &serde_json::Value, preferred: &str) -> Result<Vec<u8>, String> {
    match preferred {
        "msgpack" => {
            rmp_serde::to_vec(data).map_err(|e| format!("msgpack encode error: {}", e))
        }
        _ => serde_json::to_vec(data).map_err(|e| format!("json encode error: {}", e)),
    }
}

pub fn codec_decode(data: &[u8]) -> Result<serde_json::Value, String> {
    match CodecType::detect(data) {
        CodecType::MsgPack => {
            rmp_serde::from_slice(data).map_err(|e| format!("msgpack decode error: {}", e))
        }
        CodecType::Json | CodecType::Raw => {
            serde_json::from_slice(data).map_err(|e| format!("json decode error: {}", e))
        }
    }
}

// ---------------------------------------------------------------------------
// ConnectionPool (client-side)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub url: String,
    pub id: u64,
    pub connected: bool,
    pub last_used: f64,
}

#[derive(Debug, Clone)]
pub struct ConnectionPool {
    connections: BTreeMap<u64, ConnectionInfo>,
    next_id: u64,
    current_index: u64,
}

impl ConnectionPool {
    pub fn new() -> Self {
        Self {
            connections: BTreeMap::new(),
            next_id: 1,
            current_index: 0,
        }
    }

    pub fn register(&mut self, url: &str) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.connections.insert(
            id,
            ConnectionInfo {
                url: url.to_string(),
                id,
                connected: true,
                last_used: now_secs(),
            },
        );
        id
    }

    pub fn next(&mut self) -> Option<u64> {
        if self.connections.is_empty() {
            return None;
        }
        let ids: Vec<u64> = self.connections.keys().copied().collect();
        let idx = self.current_index as usize % ids.len();
        self.current_index = (self.current_index + 1) % ids.len() as u64;
        let id = ids[idx];
        if let Some(info) = self.connections.get_mut(&id) {
            info.last_used = now_secs();
        }
        Some(id)
    }

    pub fn mark_disconnected(&mut self, id: u64) {
        if let Some(info) = self.connections.get_mut(&id) {
            info.connected = false;
        }
    }

    pub fn mark_connected(&mut self, id: u64) {
        if let Some(info) = self.connections.get_mut(&id) {
            info.connected = true;
            info.last_used = now_secs();
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.connections.remove(&id);
    }

    pub fn active_count(&self) -> usize {
        self.connections
            .values()
            .filter(|c| c.connected)
            .count()
    }

    pub fn total_count(&self) -> usize {
        self.connections.len()
    }
}

// ---------------------------------------------------------------------------
// GracefulShutdown state
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct GracefulShutdownState {
    pub shutting_down: bool,
    pub drain_started_at: f64,
    pub drain_timeout: f64,
    pub connection_count: usize,
}

impl GracefulShutdownState {
    pub fn new(drain_timeout: f64) -> Self {
        Self {
            shutting_down: false,
            drain_started_at: 0.0,
            drain_timeout,
            connection_count: 0,
        }
    }

    pub fn start_shutdown(&mut self, connection_count: usize) {
        self.shutting_down = true;
        self.drain_started_at = now_secs();
        self.connection_count = connection_count;
    }

    pub fn is_drain_expired(&self) -> bool {
        if !self.shutting_down {
            return false;
        }
        now_secs() - self.drain_started_at > self.drain_timeout
    }

    pub fn connection_closed(&mut self) -> usize {
        self.connection_count = self.connection_count.saturating_sub(1);
        self.connection_count
    }

    pub fn reset(&mut self) {
        self.shutting_down = false;
        self.drain_started_at = 0.0;
        self.connection_count = 0;
    }
}

// ---------------------------------------------------------------------------
// Combined WebSocketFeatures container
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct WebSocketFeatures {
    pub message_size_validator: MessageSizeValidator,
    pub origin_validator: OriginValidator,
    pub rate_limiter: RateLimiter,
    pub presence: PresenceTracker,
    pub typing: TypingTracker,
    pub reconnection: ReconnectionTracker,
    pub message_ack: MessageAckTracker,
    pub backpressure: BackpressureTracker,
    pub schema_validator: SchemaValidator,
    pub connection_pool: ConnectionPool,
    pub graceful_shutdown: GracefulShutdownState,
}

impl WebSocketFeatures {
    pub fn new() -> Self {
        Self {
            message_size_validator: MessageSizeValidator::default(),
            origin_validator: OriginValidator::new(vec![], false),
            rate_limiter: RateLimiter::new(100, 10.0),
            presence: PresenceTracker::new(300.0),
            typing: TypingTracker::new(1.0),
            reconnection: ReconnectionTracker::new(100),
            message_ack: MessageAckTracker::new(3, 30.0),
            backpressure: BackpressureTracker::new(256, 128),
            schema_validator: SchemaValidator::new(),
            connection_pool: ConnectionPool::new(),
            graceful_shutdown: GracefulShutdownState::new(30.0),
        }
    }
}

impl Default for WebSocketFeatures {
    fn default() -> Self {
        Self::new()
    }
}
