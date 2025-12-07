# Container Monitor TUI

A terminal-based dashboard for monitoring Docker containers, built with Rust and ratatui.

## Features

- **Real-time monitoring** of up to 5 containers
- **Live metrics**: CPU usage, memory usage, network I/O
- **Historical graphs**: CPU and memory usage sparklines
- **Color-coded alerts**: Visual indicators for high resource usage
- **Keyboard navigation**: Easy-to-use keyboard controls

## Prerequisites

- Rust (1.70 or later)
- Docker running locally
- Docker socket accessible at `/var/run/docker.sock`

## Installation

```bash
cargo build --release
```

## Usage

Start the monitor:

```bash
cargo run --release
```

### Keyboard Controls

- `↑/↓` - Navigate between containers
- `r` - Refresh (automatic every 2 seconds)
- `q` - Quit

## Testing with Sample Containers

If you don't have containers running, you can use the included `docker-compose.yml`:

```bash
docker-compose up -d
```

This will start 5 lightweight containers for testing:

1. Nginx web server
2. Redis cache
3. PostgreSQL database
4. Busybox (idle container)
5. Alpine Linux with stress test

To stop the test containers:

```bash
docker-compose down
```

## Architecture

- **main.rs** - Application entry point and event loop
- **docker.rs** - Docker API integration using bollard
- **stats.rs** - Container statistics data structures
- **ui.rs** - TUI rendering with ratatui

## UI Layout

```
┌─────────────────────────────────────────────────────┐
│         Enterprise Container Monitor                │
├─────────────────────────────────────────────────────┤
│ Container | Status  | CPU % | Memory | Network     │
│ nginx     | running | 2.5%  | 12 MB  | 1.2 KB      │
│ redis     | running | 1.8%  | 8 MB   | 800 B       │
│ postgres  | running | 5.2%  | 45 MB  | 2.1 KB      │
│ ...                                                  │
├─────────────────────────────────────────────────────┤
│ CPU History          │ Memory History               │
│ [sparkline graph]    │ [sparkline graph]            │
├─────────────────────────────────────────────────────┤
│ Controls: ↑/↓ Navigate | q Quit | r Refresh        │
└─────────────────────────────────────────────────────┘
```

## Troubleshooting

### "Cannot connect to Docker daemon"

Ensure Docker is running and accessible:

```bash
docker ps
```

### Permission denied on Docker socket

Add your user to the docker group:

```bash
sudo usermod -aG docker $USER
```

Then log out and back in.

## License

MIT
