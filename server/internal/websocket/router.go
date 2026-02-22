package websocket

import (
	"context"
	"encoding/json"
	"log"
	"sync"
	"time"

	"github.com/canberk/gochat/internal/model"
	"github.com/canberk/gochat/internal/service"
	"github.com/google/uuid"
)

type Router struct {
	hub         *Hub
	chatService *service.ChatService
	roomService *service.RoomService
	// Rate limiting: userID -> last message time
	rateLimits sync.Map
}

func NewRouter(hub *Hub, chatService *service.ChatService, roomService *service.RoomService) *Router {
	return &Router{
		hub:         hub,
		chatService: chatService,
		roomService: roomService,
	}
}

func (r *Router) Route(ctx context.Context, client *Client, env *model.Envelope) {
	switch env.Type {
	case model.TypeChatSend:
		r.handleChatSend(ctx, client, env.Payload)
	case model.TypeChatEdit:
		r.handleChatEdit(ctx, client, env.Payload)
	case model.TypeChatHistory:
		r.handleChatHistory(ctx, client, env.Payload)
	case model.TypeRoomCreate:
		r.handleRoomCreate(ctx, client, env.Payload)
	case model.TypeRoomJoin:
		r.handleRoomJoin(ctx, client, env.Payload)
	case model.TypeRoomLeave:
		r.handleRoomLeave(ctx, client, env.Payload)
	case model.TypeRoomList:
		r.handleRoomList(ctx, client)
	case model.TypeRoomMembers:
		r.handleRoomMembers(ctx, client, env.Payload)
	case model.TypePresenceTyping:
		r.handleTyping(ctx, client, env.Payload)
	default:
		client.sendError("unknown_type", "unknown message type: "+env.Type)
	}
}

func (r *Router) checkRateLimit(userID string) bool {
	now := time.Now()
	if last, ok := r.rateLimits.Load(userID); ok {
		if now.Sub(last.(time.Time)) < 100*time.Millisecond {
			return false
		}
	}
	r.rateLimits.Store(userID, now)
	return true
}

func (r *Router) handleChatSend(ctx context.Context, client *Client, payload json.RawMessage) {
	if !r.checkRateLimit(client.UserID) {
		client.sendError("rate_limited", "sending messages too fast")
		return
	}

	var req model.ChatSend
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid chat.send payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	msg, err := r.chatService.SendMessage(ctx, userID, req)
	if err != nil {
		client.sendError("send_failed", err.Error())
		return
	}

	chatMsg := model.ChatMessage{
		ID:        msg.ID.String(),
		RoomID:    msg.RoomID.String(),
		UserID:    msg.UserID.String(),
		Username:  msg.Username,
		Content:   msg.Content,
		CreatedAt: msg.CreatedAt,
	}

	// Broadcast to all room members including sender
	r.hub.BroadcastToRoom(req.RoomID, model.TypeChatMessage, chatMsg, "")
}

func (r *Router) handleChatEdit(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.ChatEdit
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid chat.edit payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	msg, err := r.chatService.EditMessage(ctx, userID, req)
	if err != nil {
		client.sendError("edit_failed", err.Error())
		return
	}

	chatMsg := model.ChatMessage{
		ID:        msg.ID.String(),
		RoomID:    msg.RoomID.String(),
		UserID:    msg.UserID.String(),
		Username:  msg.Username,
		Content:   msg.Content,
		EditedAt:  msg.EditedAt,
		CreatedAt: msg.CreatedAt,
	}

	r.hub.BroadcastToRoom(msg.RoomID.String(), model.TypeChatEdited, chatMsg, "")
}

func (r *Router) handleChatHistory(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.ChatHistory
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid chat.history payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	resp, err := r.chatService.GetHistory(ctx, userID, req)
	if err != nil {
		client.sendError("history_failed", err.Error())
		return
	}

	r.hub.SendToClient(client.UserID, model.TypeChatHistoryResponse, resp)
}

func (r *Router) handleRoomCreate(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.RoomCreate
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid room.create payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	room, err := r.roomService.CreateRoom(ctx, userID, req)
	if err != nil {
		client.sendError("create_failed", err.Error())
		return
	}

	roomInfo := model.RoomInfo{
		ID:        room.ID.String(),
		Name:      room.Name,
		CreatedBy: room.CreatedBy.String(),
		CreatedAt: room.CreatedAt,
	}

	// Join the hub room
	r.hub.JoinRoom(client, room.ID.String())

	r.hub.SendToClient(client.UserID, model.TypeRoomCreated, roomInfo)
}

func (r *Router) handleRoomJoin(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.RoomJoin
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid room.join payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	room, err := r.roomService.JoinRoom(ctx, userID, req)
	if err != nil {
		client.sendError("join_failed", err.Error())
		return
	}

	roomInfo := model.RoomInfo{
		ID:        room.ID.String(),
		Name:      room.Name,
		CreatedBy: room.CreatedBy.String(),
		CreatedAt: room.CreatedAt,
	}

	r.hub.JoinRoom(client, room.ID.String())
	r.hub.SendToClient(client.UserID, model.TypeRoomJoined, roomInfo)
}

func (r *Router) handleRoomLeave(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.RoomLeave
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid room.leave payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	if err := r.roomService.LeaveRoom(ctx, userID, req); err != nil {
		client.sendError("leave_failed", err.Error())
		return
	}

	r.hub.LeaveRoom(client, req.RoomID)
	r.hub.SendToClient(client.UserID, model.TypeRoomLeft, req)
}

func (r *Router) handleRoomList(ctx context.Context, client *Client) {
	rooms, err := r.roomService.ListRooms(ctx)
	if err != nil {
		client.sendError("list_failed", err.Error())
		return
	}

	r.hub.SendToClient(client.UserID, model.TypeRoomListResponse, model.RoomListResponse{Rooms: rooms})
}

func (r *Router) handleRoomMembers(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.RoomMembers
	if err := json.Unmarshal(payload, &req); err != nil {
		client.sendError("invalid_payload", "invalid room.members payload")
		return
	}

	userID, _ := uuid.Parse(client.UserID)
	members, err := r.roomService.GetMembers(ctx, userID, req.RoomID)
	if err != nil {
		client.sendError("members_failed", err.Error())
		return
	}

	// Mark online status
	for i := range members {
		members[i].Online = r.hub.IsOnline(members[i].UserID)
	}

	r.hub.SendToClient(client.UserID, model.TypeRoomMembersResponse, model.RoomMembersResponse{
		RoomID:  req.RoomID,
		Members: members,
	})
}

func (r *Router) handleTyping(ctx context.Context, client *Client, payload json.RawMessage) {
	var req model.TypingIndicator
	if err := json.Unmarshal(payload, &req); err != nil {
		return
	}

	req.UserID = client.UserID
	req.Username = client.Username

	r.hub.BroadcastToRoom(req.RoomID, model.TypePresenceTyping, req, client.UserID)
	log.Printf("Typing: %s in room %s: %v", client.Username, req.RoomID, req.Typing)
}
