package websocket

import (
	"encoding/json"
	"log"
	"sync"
	"time"

	"github.com/canberk/gochat/internal/model"
)

type Hub struct {
	mu         sync.RWMutex
	clients    map[string]*Client            // userID -> client
	rooms      map[string]map[string]*Client  // roomID -> userID -> client
	register   chan *Client
	unregister chan *Client
}

func NewHub() *Hub {
	return &Hub{
		clients:    make(map[string]*Client),
		rooms:      make(map[string]map[string]*Client),
		register:   make(chan *Client, 256),
		unregister: make(chan *Client, 256),
	}
}

func (h *Hub) Run() {
	for {
		select {
		case client := <-h.register:
			h.mu.Lock()
			h.clients[client.UserID] = client
			h.mu.Unlock()
			log.Printf("Client registered: %s (%s)", client.Username, client.UserID)

		case client := <-h.unregister:
			h.mu.Lock()
			if _, ok := h.clients[client.UserID]; ok {
				delete(h.clients, client.UserID)
				// Remove from all rooms
				for roomID, members := range h.rooms {
					if _, ok := members[client.UserID]; ok {
						delete(members, client.UserID)
						if len(members) == 0 {
							delete(h.rooms, roomID)
						}
						// Notify room about offline
						h.broadcastToRoomLocked(roomID, model.TypePresenceOffline, model.PresenceUpdate{
							UserID:   client.UserID,
							Username: client.Username,
							RoomID:   roomID,
							Online:   false,
						}, "")
					}
				}
			}
			h.mu.Unlock()
			log.Printf("Client unregistered: %s (%s)", client.Username, client.UserID)
		}
	}
}

func (h *Hub) JoinRoom(client *Client, roomID string) {
	h.mu.Lock()
	defer h.mu.Unlock()

	if h.rooms[roomID] == nil {
		h.rooms[roomID] = make(map[string]*Client)
	}
	h.rooms[roomID][client.UserID] = client

	// Notify room about new online member
	h.broadcastToRoomLocked(roomID, model.TypePresenceOnline, model.PresenceUpdate{
		UserID:   client.UserID,
		Username: client.Username,
		RoomID:   roomID,
		Online:   true,
	}, "")
}

func (h *Hub) LeaveRoom(client *Client, roomID string) {
	h.mu.Lock()
	defer h.mu.Unlock()

	if members, ok := h.rooms[roomID]; ok {
		delete(members, client.UserID)
		if len(members) == 0 {
			delete(h.rooms, roomID)
		}
	}

	h.broadcastToRoomLocked(roomID, model.TypePresenceOffline, model.PresenceUpdate{
		UserID:   client.UserID,
		Username: client.Username,
		RoomID:   roomID,
		Online:   false,
	}, "")
}

func (h *Hub) BroadcastToRoom(roomID, msgType string, payload any, excludeUserID string) {
	h.mu.RLock()
	defer h.mu.RUnlock()
	h.broadcastToRoomLocked(roomID, msgType, payload, excludeUserID)
}

func (h *Hub) broadcastToRoomLocked(roomID, msgType string, payload any, excludeUserID string) {
	members, ok := h.rooms[roomID]
	if !ok {
		return
	}

	data, err := json.Marshal(payload)
	if err != nil {
		log.Printf("marshal error: %v", err)
		return
	}

	env := model.Envelope{
		Type:      msgType,
		Payload:   data,
		Timestamp: time.Now(),
	}

	envData, err := json.Marshal(env)
	if err != nil {
		log.Printf("marshal envelope error: %v", err)
		return
	}

	for userID, client := range members {
		if userID == excludeUserID {
			continue
		}
		select {
		case client.send <- envData:
		default:
			log.Printf("send buffer full for client %s", userID)
		}
	}
}

func (h *Hub) SendToClient(userID string, msgType string, payload any) {
	h.mu.RLock()
	client, ok := h.clients[userID]
	h.mu.RUnlock()

	if !ok {
		return
	}

	data, err := json.Marshal(payload)
	if err != nil {
		return
	}

	env := model.Envelope{
		Type:      msgType,
		Payload:   data,
		Timestamp: time.Now(),
	}

	envData, err := json.Marshal(env)
	if err != nil {
		return
	}

	select {
	case client.send <- envData:
	default:
	}
}

func (h *Hub) IsOnline(userID string) bool {
	h.mu.RLock()
	defer h.mu.RUnlock()
	_, ok := h.clients[userID]
	return ok
}

func (h *Hub) GetRoomClients(roomID string) []string {
	h.mu.RLock()
	defer h.mu.RUnlock()

	members, ok := h.rooms[roomID]
	if !ok {
		return nil
	}

	ids := make([]string, 0, len(members))
	for id := range members {
		ids = append(ids, id)
	}
	return ids
}

func (h *Hub) Register(client *Client)   { h.register <- client }
func (h *Hub) Unregister(client *Client) { h.unregister <- client }
