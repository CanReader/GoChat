package server

import (
	"context"
	"fmt"
	"log"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/canberk/gochat/internal/auth"
	"github.com/canberk/gochat/internal/config"
	"github.com/canberk/gochat/internal/database"
	"github.com/canberk/gochat/internal/handler"
	"github.com/canberk/gochat/internal/middleware"
	"github.com/canberk/gochat/internal/repository"
	"github.com/canberk/gochat/internal/service"
	"github.com/canberk/gochat/internal/websocket"
)

func Run() error {
	cfg := config.Load()
	ctx := context.Background()

	// Database
	pool, err := database.Connect(ctx, cfg.DatabaseURL)
	if err != nil {
		return fmt.Errorf("database connection: %w", err)
	}
	defer pool.Close()

	if err := database.RunMigrations(ctx, pool); err != nil {
		return fmt.Errorf("migrations: %w", err)
	}

	// Repositories
	userRepo := repository.NewUserRepo(pool)
	roomRepo := repository.NewRoomRepo(pool)
	messageRepo := repository.NewMessageRepo(pool)

	// Services
	jwtService := auth.NewJWTService(cfg.JWTSecret, cfg.JWTExpiry)
	authService := service.NewAuthService(userRepo, jwtService)
	chatService := service.NewChatService(messageRepo, roomRepo)
	roomService := service.NewRoomService(roomRepo)

	// WebSocket
	hub := websocket.NewHub()
	go hub.Run()
	router := websocket.NewRouter(hub, chatService, roomService)

	// Handlers
	authHandler := handler.NewAuthHandler(authService)
	wsHandler := handler.NewWSHandler(hub, router, jwtService, roomRepo)

	// Routes
	mux := http.NewServeMux()
	mux.HandleFunc("POST /api/auth/register", authHandler.Register)
	mux.HandleFunc("POST /api/auth/login", authHandler.Login)
	mux.HandleFunc("GET /api/health", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.Write([]byte(`{"status":"ok"}`))
	})
	mux.HandleFunc("GET /ws", wsHandler.HandleUpgrade)

	// Server
	srv := &http.Server{
		Addr:         ":" + cfg.Port,
		Handler:      middleware.CORS(mux),
		ReadTimeout:  15 * time.Second,
		WriteTimeout: 15 * time.Second,
		IdleTimeout:  60 * time.Second,
	}

	// Graceful shutdown
	stop := make(chan os.Signal, 1)
	signal.Notify(stop, os.Interrupt, syscall.SIGTERM)

	go func() {
		log.Printf("GoChat server starting on :%s", cfg.Port)
		if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			log.Fatalf("Server error: %v", err)
		}
	}()

	<-stop
	log.Println("Shutting down server...")

	shutdownCtx, cancel := context.WithTimeout(ctx, 10*time.Second)
	defer cancel()

	return srv.Shutdown(shutdownCtx)
}
