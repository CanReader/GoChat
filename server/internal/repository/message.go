package repository

import (
	"context"
	"fmt"
	"time"

	"github.com/canberk/gochat/internal/model"
	"github.com/google/uuid"
	"github.com/jackc/pgx/v5/pgxpool"
)

type MessageRepo struct {
	pool *pgxpool.Pool
}

func NewMessageRepo(pool *pgxpool.Pool) *MessageRepo {
	return &MessageRepo{pool: pool}
}

func (r *MessageRepo) Create(ctx context.Context, roomID, userID uuid.UUID, content string) (*model.Message, error) {
	msg := &model.Message{
		ID:      uuid.New(),
		RoomID:  roomID,
		UserID:  userID,
		Content: content,
	}
	err := r.pool.QueryRow(ctx,
		`INSERT INTO messages (id, room_id, user_id, content) VALUES ($1, $2, $3, $4) RETURNING created_at`,
		msg.ID, msg.RoomID, msg.UserID, msg.Content,
	).Scan(&msg.CreatedAt)
	if err != nil {
		return nil, fmt.Errorf("create message: %w", err)
	}

	// Fetch username
	err = r.pool.QueryRow(ctx, `SELECT username FROM users WHERE id = $1`, userID).Scan(&msg.Username)
	if err != nil {
		return nil, fmt.Errorf("get username: %w", err)
	}
	return msg, nil
}

func (r *MessageRepo) Update(ctx context.Context, messageID uuid.UUID, content string) (*model.Message, error) {
	msg := &model.Message{}
	now := time.Now()
	err := r.pool.QueryRow(ctx,
		`UPDATE messages SET content = $1, edited_at = $2 WHERE id = $3
		 RETURNING id, room_id, user_id, content, edited_at, created_at`,
		content, now, messageID,
	).Scan(&msg.ID, &msg.RoomID, &msg.UserID, &msg.Content, &msg.EditedAt, &msg.CreatedAt)
	if err != nil {
		return nil, fmt.Errorf("update message: %w", err)
	}

	err = r.pool.QueryRow(ctx, `SELECT username FROM users WHERE id = $1`, msg.UserID).Scan(&msg.Username)
	if err != nil {
		return nil, fmt.Errorf("get username: %w", err)
	}
	return msg, nil
}

func (r *MessageRepo) GetByID(ctx context.Context, id uuid.UUID) (*model.Message, error) {
	msg := &model.Message{}
	err := r.pool.QueryRow(ctx,
		`SELECT m.id, m.room_id, m.user_id, u.username, m.content, m.edited_at, m.created_at
		 FROM messages m JOIN users u ON m.user_id = u.id WHERE m.id = $1`, id,
	).Scan(&msg.ID, &msg.RoomID, &msg.UserID, &msg.Username, &msg.Content, &msg.EditedAt, &msg.CreatedAt)
	if err != nil {
		return nil, fmt.Errorf("get message: %w", err)
	}
	return msg, nil
}

func (r *MessageRepo) GetHistory(ctx context.Context, roomID uuid.UUID, before *time.Time, limit int) ([]model.Message, error) {
	if limit <= 0 || limit > 100 {
		limit = 50
	}

	query := `SELECT m.id, m.room_id, m.user_id, u.username, m.content, m.edited_at, m.created_at
		 FROM messages m JOIN users u ON m.user_id = u.id
		 WHERE m.room_id = $1`
	args := []any{roomID}

	if before != nil {
		query += ` AND m.created_at < $2 ORDER BY m.created_at DESC LIMIT $3`
		args = append(args, *before, limit)
	} else {
		query += ` ORDER BY m.created_at DESC LIMIT $2`
		args = append(args, limit)
	}

	rows, err := r.pool.Query(ctx, query, args...)
	if err != nil {
		return nil, fmt.Errorf("get history: %w", err)
	}
	defer rows.Close()

	var messages []model.Message
	for rows.Next() {
		var m model.Message
		if err := rows.Scan(&m.ID, &m.RoomID, &m.UserID, &m.Username, &m.Content, &m.EditedAt, &m.CreatedAt); err != nil {
			return nil, fmt.Errorf("scan message: %w", err)
		}
		messages = append(messages, m)
	}

	// Reverse to get chronological order
	for i, j := 0, len(messages)-1; i < j; i, j = i+1, j-1 {
		messages[i], messages[j] = messages[j], messages[i]
	}
	return messages, nil
}
