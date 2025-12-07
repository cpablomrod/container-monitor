.PHONY: help build run test-containers stop-containers clean

help:
	@echo "Container Monitor TUI - Makefile"
	@echo ""
	@echo "Available targets:"
	@echo "  make build            - Build the project in release mode"
	@echo "  make run              - Run the container monitor"
	@echo "  make test-containers  - Start 5 test containers"
	@echo "  make stop-containers  - Stop and remove test containers"
	@echo "  make clean            - Clean build artifacts"

build:
	cargo build --release

run: build
	./target/release/container-monitor

test-containers:
	@echo "Starting test containers..."
	docker-compose up -d
	@echo ""
	@echo "Waiting for containers to initialize..."
	@sleep 3
	@echo "Test containers are ready!"
	@docker ps --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}"

stop-containers:
	@echo "Stopping test containers..."
	docker-compose down
	@echo "Test containers stopped and removed."

clean:
	cargo clean
	@echo "Build artifacts cleaned."
