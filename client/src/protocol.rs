use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub payload: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

impl Envelope {
    pub fn new(msg_type: &str, payload: impl Serialize) -> Self {
        Self {
            msg_type: msg_type.to_string(),
            payload: serde_json::to_value(payload).unwrap_or_default(),
            timestamp: Utc::now(),
        }
    }
}

// Chat payloads

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSend {
    pub room_id: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub room_id: String,
    pub user_id: String,
    pub username: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatEdit {
    pub message_id: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatHistory {
    pub room_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatHistoryResponse {
    pub room_id: String,
    pub messages: Vec<ChatMessage>,
    pub has_more: bool,
}

// Room payloads

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomCreate {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomJoin {
    pub room_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomLeave {
    pub room_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomInfo {
    pub id: String,
    pub name: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomListResponse {
    pub rooms: Vec<RoomInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomMembers {
    pub room_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomMembersResponse {
    pub room_id: String,
    pub members: Vec<MemberInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberInfo {
    pub user_id: String,
    pub username: String,
    pub online: bool,
}

// Presence payloads

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceUpdate {
    pub user_id: String,
    pub username: String,
    pub room_id: String,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypingIndicator {
    pub room_id: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub username: String,
    pub typing: bool,
}

// System payloads

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemError {
    pub code: String,
    pub message: String,
}

// Auth payloads (REST)

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: String,
    pub username: String,
}

// Message type constants
pub mod types {
    pub const CHAT_SEND: &str = "chat.send";
    pub const CHAT_MESSAGE: &str = "chat.message";
    pub const CHAT_EDIT: &str = "chat.edit";
    pub const CHAT_EDITED: &str = "chat.edited";
    pub const CHAT_HISTORY: &str = "chat.history";
    pub const CHAT_HISTORY_RESPONSE: &str = "chat.history.response";

    pub const ROOM_CREATE: &str = "room.create";
    pub const ROOM_CREATED: &str = "room.created";
    pub const ROOM_JOIN: &str = "room.join";
    pub const ROOM_JOINED: &str = "room.joined";
    pub const ROOM_LEAVE: &str = "room.leave";
    pub const ROOM_LEFT: &str = "room.left";
    pub const ROOM_LIST: &str = "room.list";
    pub const ROOM_LIST_RESPONSE: &str = "room.list.response";
    pub const ROOM_MEMBERS: &str = "room.members";
    pub const ROOM_MEMBERS_RESPONSE: &str = "room.members.response";

    pub const PRESENCE_ONLINE: &str = "presence.online";
    pub const PRESENCE_OFFLINE: &str = "presence.offline";
    pub const PRESENCE_TYPING: &str = "presence.typing";

    pub const SYSTEM_ERROR: &str = "system.error";
    pub const SYSTEM_PING: &str = "system.ping";
    pub const SYSTEM_PONG: &str = "system.pong";
}
