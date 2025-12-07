# Quick Start Guide

## 🚀 Getting Started in 3 Steps

### 1. Start Test Containers (Optional)

If you don't have containers running, start the test environment:

```bash
make test-containers
# or
docker-compose up -d
```

This creates 5 containers simulating an enterprise environment:
- **enterprise-web**: Nginx web server
- **enterprise-cache**: Redis cache
- **enterprise-db**: PostgreSQL database  
- **enterprise-worker**: Background worker
- **enterprise-api**: API service with load

### 2. Run the Monitor

```bash
make run
# or
cargo run --release
# or
./start.sh
```

### 3. Navigate the Dashboard

- **↑/↓** - Select different containers
- **r** - Manual refresh (auto-refreshes every 2 seconds)
- **q** - Quit

## 📊 Dashboard Features

```
┌─────────────────────────────────────────────────────┐
│         Enterprise Container Monitor                │  ← Title bar
├─────────────────────────────────────────────────────┤
│ Container    │ Status  │ CPU % │ Memory            │  ← Stats table
│ enterprise-  │ running │ 2.5%  │ 12 MB / 128 MB    │    (5 containers)
│ web          │         │       │ (9.4%)            │
├─────────────────────────────────────────────────────┤
│ CPU History (0-100%)    │ Memory History (MB)      │  ← Live graphs
│ ▁▂▃▄▅▆▇█                │ ▁▁▂▂▃▃▄▄                 │    for selected
└─────────────────────────────────────────────────────┘    container
```

### Color Coding

- **Green**: Healthy (< 50% resource usage)
- **Yellow**: Warning (50-80% resource usage)  
- **Red**: Critical (> 80% resource usage)

## 🛠️ Common Tasks

### View Container Stats
The dashboard automatically shows:
- Real-time CPU usage percentage
- Memory usage with limits
- Network RX/TX bytes
- 60-second historical graphs

### Monitor Specific Container
Use arrow keys to select a container. The bottom graphs will update to show that container's history.

### Stop Test Containers
```bash
make stop-containers
# or
docker-compose down
```

## 🐛 Troubleshooting

### "Cannot connect to Docker daemon"
```bash
# Check Docker is running
docker ps

# On macOS, start Docker Desktop
open -a Docker
```

### "Permission denied"
```bash
# Add yourself to docker group (Linux)
sudo usermod -aG docker $USER
# Then log out and back in
```

### No containers showing
The dashboard will show placeholder entries if fewer than 5 containers are running. Start the test containers with `make test-containers`.

## 📁 Project Structure

```
container-monitor/
├── src/
│   ├── main.rs      # App entry & event loop
│   ├── docker.rs    # Docker API (bollard)
│   ├── stats.rs     # Data structures
│   └── ui.rs        # TUI rendering (ratatui)
├── Cargo.toml       # Dependencies
├── docker-compose.yml  # Test containers
├── Makefile         # Convenience commands
└── README.md        # Full documentation
```

## 🔧 Development

```bash
# Build in debug mode
cargo build

# Run with debug logging
RUST_LOG=debug cargo run

# Run tests (when added)
cargo test

# Format code
cargo fmt

# Lint
cargo clippy
```

## 📝 Next Steps

- Add more containers to monitor
- Customize refresh interval in `src/docker.rs` (line 97)
- Extend UI with more metrics
- Add log streaming panel
- Export metrics to file

Enjoy monitoring your containers! 🐳
