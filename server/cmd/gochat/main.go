package main

import (
	"log"

	"github.com/canberk/gochat/internal/server"
)

func main() {
	log.SetFlags(log.LstdFlags | log.Lshortfile)
	if err := server.Run(); err != nil {
		log.Fatalf("Fatal: %v", err)
	}
}
