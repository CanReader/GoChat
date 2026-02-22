package model

import (
	"encoding/json"
	"time"
)

// Envelope is the top-level WebSocket message wrapper.
type Envelope struct {
	Type      string          `json:"type"`
	Payload   json.RawMessage `json:"payload"`
	Timestamp time.Time       `json:"timestamp"`
}

// Chat payloads

type ChatSend struct {
	RoomID  string `json:"room_id"`
	Content string `json:"content"`
}

type ChatMessage struct {
	ID        string     `json:"id"`
	RoomID    string     `json:"room_id"`
	UserID    string     `json:"user_id"`
	Username  string     `json:"username"`
	Content   string     `json:"content"`
	EditedAt  *time.Time `json:"edited_at,omitempty"`
	CreatedAt time.Time  `json:"created_at"`
}

type ChatEdit struct {
	MessageID string `json:"message_id"`
	Content   string `json:"content"`
}

type ChatHistory struct {
	RoomID string `json:"room_id"`
	Before string `json:"before,omitempty"`
	Limit  int    `json:"limit,omitempty"`
}

type ChatHistoryResponse struct {
	RoomID   string        `json:"room_id"`
	Messages []ChatMessage `json:"messages"`
	HasMore  bool          `json:"has_more"`
}

// Room payloads

type RoomCreate struct {
	Name string `json:"name"`
}

type RoomJoin struct {
	RoomID string `json:"room_id"`
}

type RoomLeave struct {
	RoomID string `json:"room_id"`
}

type RoomInfo struct {
	ID        string    `json:"id"`
	Name      string    `json:"name"`
	CreatedBy string    `json:"created_by"`
	CreatedAt time.Time `json:"created_at"`
}

type RoomListResponse struct {
	Rooms []RoomInfo `json:"rooms"`
}

type RoomMembers struct {
	RoomID string `json:"room_id"`
}

type RoomMembersResponse struct {
	RoomID  string       `json:"room_id"`
	Members []MemberInfo `json:"members"`
}

type MemberInfo struct {
	UserID   string `json:"user_id"`
	Username string `json:"username"`
	Online   bool   `json:"online"`
}

// Presence payloads

type PresenceUpdate struct {
	UserID   string `json:"user_id"`
	Username string `json:"username"`
	RoomID   string `json:"room_id"`
	Online   bool   `json:"online"`
}

type TypingIndicator struct {
	RoomID   string `json:"room_id"`
	UserID   string `json:"user_id"`
	Username string `json:"username"`
	Typing   bool   `json:"typing"`
}

// System payloads

type SystemError struct {
	Code    string `json:"code"`
	Message string `json:"message"`
}

// Message type constants
const (
	TypeChatSend    = "chat.send"
	TypeChatMessage = "chat.message"
	TypeChatEdit    = "chat.edit"
	TypeChatEdited  = "chat.edited"
	TypeChatHistory = "chat.history"
	TypeChatHistoryResponse = "chat.history.response"

	TypeRoomCreate  = "room.create"
	TypeRoomCreated = "room.created"
	TypeRoomJoin    = "room.join"
	TypeRoomJoined  = "room.joined"
	TypeRoomLeave   = "room.leave"
	TypeRoomLeft    = "room.left"
	TypeRoomList    = "room.list"
	TypeRoomListResponse = "room.list.response"
	TypeRoomMembers = "room.members"
	TypeRoomMembersResponse = "room.members.response"

	TypePresenceOnline  = "presence.online"
	TypePresenceOffline = "presence.offline"
	TypePresenceTyping  = "presence.typing"

	TypeSystemError = "system.error"
	TypeSystemPing  = "system.ping"
	TypeSystemPong  = "system.pong"
)
