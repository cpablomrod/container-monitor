mod docker;
mod stats;
mod ui;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use docker::DockerMonitor;
use ratatui::{backend::CrosstermBackend, Terminal};
use stats::ContainerStats;
use std::io;
use tokio::sync::mpsc;

struct App {
    containers: Vec<ContainerStats>,
    selected: usize,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            containers: Vec::new(),
            selected: 0,
            should_quit: false,
        }
    }

    fn update_containers(&mut self, containers: Vec<ContainerStats>) {
        self.containers = containers;
        if self.selected >= self.containers.len() && !self.containers.is_empty() {
            self.selected = self.containers.len() - 1;
        }
    }

    fn next(&mut self) {
        if !self.containers.is_empty() {
            self.selected = (self.selected + 1) % self.containers.len();
        }
    }

    fn previous(&mut self) {
        if !self.containers.is_empty() {
            if self.selected > 0 {
                self.selected -= 1;
            } else {
                self.selected = self.containers.len() - 1;
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Setup Docker monitor
    let monitor = DockerMonitor::new()?;
    let (tx, mut rx) = mpsc::unbounded_channel();

    // Spawn monitoring task
    let _monitor_handle = tokio::spawn(async move {
        if let Err(e) = monitor.monitor_containers(tx).await {
            eprintln!("Monitor error: {}", e);
        }
    });

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new();

    // Main loop
    loop {
        // Try to receive updated stats (non-blocking)
        while let Ok(containers) = rx.try_recv() {
            app.update_containers(containers);
        }

        // Render UI
        terminal.draw(|f| {
            ui::render(f, &app.containers, app.selected);
        })?;

        // Handle input (with timeout)
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => {
                        app.should_quit = true;
                    }
                    KeyCode::Down => {
                        app.next();
                    }
                    KeyCode::Up => {
                        app.previous();
                    }
                    KeyCode::Char('r') => {
                        // Refresh is automatic, this is just for user feedback
                    }
                    _ => {}
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Cleanup
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}
