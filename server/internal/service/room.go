package service

import (
	"context"
	"fmt"

	"github.com/canberk/gochat/internal/model"
	"github.com/canberk/gochat/internal/repository"
	"github.com/google/uuid"
)

type RoomService struct {
	roomRepo *repository.RoomRepo
}

func NewRoomService(roomRepo *repository.RoomRepo) *RoomService {
	return &RoomService{roomRepo: roomRepo}
}

func (s *RoomService) CreateRoom(ctx context.Context, userID uuid.UUID, req model.RoomCreate) (*model.Room, error) {
	if len(req.Name) < 2 || len(req.Name) > 100 {
		return nil, fmt.Errorf("room name must be 2-100 characters")
	}

	room, err := s.roomRepo.Create(ctx, req.Name, userID)
	if err != nil {
		return nil, fmt.Errorf("room name already taken")
	}

	// Auto-join the creator
	if err := s.roomRepo.AddMember(ctx, room.ID, userID); err != nil {
		return nil, fmt.Errorf("join room: %w", err)
	}

	return room, nil
}

func (s *RoomService) JoinRoom(ctx context.Context, userID uuid.UUID, req model.RoomJoin) (*model.Room, error) {
	roomID, err := uuid.Parse(req.RoomID)
	if err != nil {
		return nil, fmt.Errorf("invalid room id")
	}

	room, err := s.roomRepo.GetByID(ctx, roomID)
	if err != nil {
		return nil, fmt.Errorf("room not found")
	}

	if err := s.roomRepo.AddMember(ctx, roomID, userID); err != nil {
		return nil, fmt.Errorf("join room: %w", err)
	}

	return room, nil
}

func (s *RoomService) LeaveRoom(ctx context.Context, userID uuid.UUID, req model.RoomLeave) error {
	roomID, err := uuid.Parse(req.RoomID)
	if err != nil {
		return fmt.Errorf("invalid room id")
	}

	return s.roomRepo.RemoveMember(ctx, roomID, userID)
}

func (s *RoomService) ListRooms(ctx context.Context) ([]model.RoomInfo, error) {
	rooms, err := s.roomRepo.List(ctx)
	if err != nil {
		return nil, err
	}

	result := make([]model.RoomInfo, len(rooms))
	for i, r := range rooms {
		result[i] = model.RoomInfo{
			ID:        r.ID.String(),
			Name:      r.Name,
			CreatedBy: r.CreatedBy.String(),
			CreatedAt: r.CreatedAt,
		}
	}
	return result, nil
}

func (s *RoomService) ListUserRooms(ctx context.Context, userID uuid.UUID) ([]model.RoomInfo, error) {
	rooms, err := s.roomRepo.ListForUser(ctx, userID)
	if err != nil {
		return nil, err
	}

	result := make([]model.RoomInfo, len(rooms))
	for i, r := range rooms {
		result[i] = model.RoomInfo{
			ID:        r.ID.String(),
			Name:      r.Name,
			CreatedBy: r.CreatedBy.String(),
			CreatedAt: r.CreatedAt,
		}
	}
	return result, nil
}

func (s *RoomService) GetMembers(ctx context.Context, userID uuid.UUID, roomID string) ([]model.MemberInfo, error) {
	rid, err := uuid.Parse(roomID)
	if err != nil {
		return nil, fmt.Errorf("invalid room id")
	}

	isMember, err := s.roomRepo.IsMember(ctx, rid, userID)
	if err != nil || !isMember {
		return nil, fmt.Errorf("not a member of this room")
	}

	users, err := s.roomRepo.GetMembers(ctx, rid)
	if err != nil {
		return nil, err
	}

	result := make([]model.MemberInfo, len(users))
	for i, u := range users {
		result[i] = model.MemberInfo{
			UserID:   u.ID.String(),
			Username: u.Username,
		}
	}
	return result, nil
}
