.PHONY: db server client build-server build-client clean

# Start PostgreSQL
db:
	docker compose up -d postgres

# Stop PostgreSQL
db-stop:
	docker compose down

# Run the Go server
server:
	cd server && go run ./cmd/gochat

# Run the Rust client
client:
	cd client && cargo run

# Build both
build-server:
	cd server && go build -o ../bin/gochat ./cmd/gochat

build-client:
	cd client && cargo build --release && cp target/release/gochat-client ../bin/

build: build-server build-client

# Clean
clean:
	rm -rf bin/
	cd client && cargo clean
