package handler

import (
	"log"
	"net/http"

	"github.com/canberk/gochat/internal/auth"
	"github.com/canberk/gochat/internal/repository"
	wslib "github.com/canberk/gochat/internal/websocket"
	"github.com/google/uuid"
	ws "nhooyr.io/websocket"
)

type WSHandler struct {
	hub      *wslib.Hub
	router   *wslib.Router
	jwt      *auth.JWTService
	roomRepo *repository.RoomRepo
}

func NewWSHandler(hub *wslib.Hub, router *wslib.Router, jwt *auth.JWTService, roomRepo *repository.RoomRepo) *WSHandler {
	return &WSHandler{hub: hub, router: router, jwt: jwt, roomRepo: roomRepo}
}

func (h *WSHandler) HandleUpgrade(w http.ResponseWriter, r *http.Request) {
	token := r.URL.Query().Get("token")
	if token == "" {
		http.Error(w, "missing token", http.StatusUnauthorized)
		return
	}

	claims, err := h.jwt.ValidateToken(token)
	if err != nil {
		http.Error(w, "invalid token", http.StatusUnauthorized)
		return
	}

	conn, err := ws.Accept(w, r, &ws.AcceptOptions{
		InsecureSkipVerify: true, // Allow all origins in dev
	})
	if err != nil {
		log.Printf("ws accept error: %v", err)
		return
	}

	client := wslib.NewClient(h.hub, conn, claims.UserID, claims.Username, h.router)
	h.hub.Register(client)

	// Auto-join all rooms the user is a member of
	userID, _ := uuid.Parse(claims.UserID)
	rooms, err := h.roomRepo.ListForUser(r.Context(), userID)
	if err == nil {
		for _, room := range rooms {
			h.hub.JoinRoom(client, room.ID.String())
		}
	}

	ctx := r.Context()
	go client.WritePump(ctx)
	client.ReadPump(ctx)
}
