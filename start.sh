#!/bin/bash

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}Container Monitor TUI${NC}"
echo "======================="
echo ""

# Check if Docker is running
if ! docker info > /dev/null 2>&1; then
    echo -e "${YELLOW}Warning: Docker is not running or not accessible${NC}"
    echo "Please start Docker and ensure you have permissions to access it."
    exit 1
fi

# Check for running containers
CONTAINER_COUNT=$(docker ps --format '{{.ID}}' | wc -l)

if [ "$CONTAINER_COUNT" -eq 0 ]; then
    echo -e "${YELLOW}No containers are currently running.${NC}"
    echo ""
    echo "Would you like to start the test containers? (y/n)"
    read -r response
    if [[ "$response" =~ ^[Yy]$ ]]; then
        echo "Starting test containers..."
        docker-compose up -d
        echo "Waiting for containers to start..."
        sleep 3
    fi
fi

echo ""
echo "Starting Container Monitor..."
echo "Controls: ↑/↓ to navigate, 'q' to quit"
echo ""

# Run the monitor
cargo run --release
