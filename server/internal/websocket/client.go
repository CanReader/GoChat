package websocket

import (
	"context"
	"encoding/json"
	"log"
	"time"

	"github.com/canberk/gochat/internal/model"
	ws "nhooyr.io/websocket"
)

const (
	writeWait      = 10 * time.Second
	pongWait       = 60 * time.Second
	pingInterval   = 30 * time.Second
	maxMessageSize = 8192
	sendBufSize    = 256
)

type Client struct {
	UserID   string
	Username string
	hub      *Hub
	conn     *ws.Conn
	send     chan []byte
	router   *Router
}

func NewClient(hub *Hub, conn *ws.Conn, userID, username string, router *Router) *Client {
	return &Client{
		UserID:   userID,
		Username: username,
		hub:      hub,
		conn:     conn,
		send:     make(chan []byte, sendBufSize),
		router:   router,
	}
}

func (c *Client) ReadPump(ctx context.Context) {
	defer func() {
		c.hub.Unregister(c)
		c.conn.Close(ws.StatusNormalClosure, "")
	}()

	c.conn.SetReadLimit(maxMessageSize)

	for {
		_, data, err := c.conn.Read(ctx)
		if err != nil {
			if ws.CloseStatus(err) != ws.StatusNormalClosure {
				log.Printf("read error for %s: %v", c.UserID, err)
			}
			return
		}

		var env model.Envelope
		if err := json.Unmarshal(data, &env); err != nil {
			c.sendError("parse_error", "invalid message format")
			continue
		}

		// Handle ping/pong at client level
		if env.Type == model.TypeSystemPing {
			c.sendEnvelope(model.TypeSystemPong, nil)
			continue
		}

		c.router.Route(ctx, c, &env)
	}
}

func (c *Client) WritePump(ctx context.Context) {
	ticker := time.NewTicker(pingInterval)
	defer func() {
		ticker.Stop()
		c.conn.Close(ws.StatusNormalClosure, "")
	}()

	for {
		select {
		case message, ok := <-c.send:
			if !ok {
				return
			}
			wctx, cancel := context.WithTimeout(ctx, writeWait)
			err := c.conn.Write(wctx, ws.MessageText, message)
			cancel()
			if err != nil {
				log.Printf("write error for %s: %v", c.UserID, err)
				return
			}

		case <-ticker.C:
			// Send application-level ping
			c.sendEnvelope(model.TypeSystemPing, nil)

		case <-ctx.Done():
			return
		}
	}
}

func (c *Client) sendEnvelope(msgType string, payload any) {
	var rawPayload json.RawMessage
	if payload != nil {
		data, err := json.Marshal(payload)
		if err != nil {
			return
		}
		rawPayload = data
	}

	env := model.Envelope{
		Type:      msgType,
		Payload:   rawPayload,
		Timestamp: time.Now(),
	}

	data, err := json.Marshal(env)
	if err != nil {
		return
	}

	select {
	case c.send <- data:
	default:
	}
}

func (c *Client) sendError(code, message string) {
	c.sendEnvelope(model.TypeSystemError, model.SystemError{
		Code:    code,
		Message: message,
	})
}

func (c *Client) Send(data []byte) {
	select {
	case c.send <- data:
	default:
	}
}
