package service

import (
	"context"
	"fmt"
	"time"

	"github.com/canberk/gochat/internal/model"
	"github.com/canberk/gochat/internal/repository"
	"github.com/google/uuid"
)

type ChatService struct {
	messageRepo *repository.MessageRepo
	roomRepo    *repository.RoomRepo
}

func NewChatService(messageRepo *repository.MessageRepo, roomRepo *repository.RoomRepo) *ChatService {
	return &ChatService{messageRepo: messageRepo, roomRepo: roomRepo}
}

func (s *ChatService) SendMessage(ctx context.Context, userID uuid.UUID, req model.ChatSend) (*model.Message, error) {
	roomID, err := uuid.Parse(req.RoomID)
	if err != nil {
		return nil, fmt.Errorf("invalid room id")
	}

	if len(req.Content) == 0 || len(req.Content) > 4000 {
		return nil, fmt.Errorf("message must be 1-4000 characters")
	}

	isMember, err := s.roomRepo.IsMember(ctx, roomID, userID)
	if err != nil || !isMember {
		return nil, fmt.Errorf("not a member of this room")
	}

	return s.messageRepo.Create(ctx, roomID, userID, req.Content)
}

func (s *ChatService) EditMessage(ctx context.Context, userID uuid.UUID, req model.ChatEdit) (*model.Message, error) {
	msgID, err := uuid.Parse(req.MessageID)
	if err != nil {
		return nil, fmt.Errorf("invalid message id")
	}

	msg, err := s.messageRepo.GetByID(ctx, msgID)
	if err != nil {
		return nil, fmt.Errorf("message not found")
	}

	if msg.UserID != userID {
		return nil, fmt.Errorf("can only edit your own messages")
	}

	if len(req.Content) == 0 || len(req.Content) > 4000 {
		return nil, fmt.Errorf("message must be 1-4000 characters")
	}

	return s.messageRepo.Update(ctx, msgID, req.Content)
}

func (s *ChatService) GetHistory(ctx context.Context, userID uuid.UUID, req model.ChatHistory) (*model.ChatHistoryResponse, error) {
	roomID, err := uuid.Parse(req.RoomID)
	if err != nil {
		return nil, fmt.Errorf("invalid room id")
	}

	isMember, err := s.roomRepo.IsMember(ctx, roomID, userID)
	if err != nil || !isMember {
		return nil, fmt.Errorf("not a member of this room")
	}

	limit := req.Limit
	if limit <= 0 {
		limit = 50
	}

	var before *time.Time
	if req.Before != "" {
		t, err := time.Parse(time.RFC3339Nano, req.Before)
		if err == nil {
			before = &t
		}
	}

	messages, err := s.messageRepo.GetHistory(ctx, roomID, before, limit+1)
	if err != nil {
		return nil, err
	}

	hasMore := len(messages) > limit
	if hasMore {
		messages = messages[len(messages)-limit:]
	}

	chatMessages := make([]model.ChatMessage, len(messages))
	for i, m := range messages {
		chatMessages[i] = model.ChatMessage{
			ID:        m.ID.String(),
			RoomID:    m.RoomID.String(),
			UserID:    m.UserID.String(),
			Username:  m.Username,
			Content:   m.Content,
			EditedAt:  m.EditedAt,
			CreatedAt: m.CreatedAt,
		}
	}

	return &model.ChatHistoryResponse{
		RoomID:   req.RoomID,
		Messages: chatMessages,
		HasMore:  hasMore,
	}, nil
}
