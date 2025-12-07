use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Sparkline, Table},
    Frame,
};

use crate::stats::ContainerStats;

pub fn render(f: &mut Frame, containers: &[ContainerStats], selected: usize) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Length(3),  // Header
                Constraint::Min(15),    // Container stats table
                Constraint::Length(8),  // CPU/Memory graphs
                Constraint::Length(3),  // Footer
            ]
            .as_ref(),
        )
        .split(f.size());

    render_header(f, chunks[0]);
    render_container_table(f, chunks[1], containers, selected);
    render_graphs(f, chunks[2], containers, selected);
    render_footer(f, chunks[3]);
}

fn render_header(f: &mut Frame, area: Rect) {
    let header = Paragraph::new("Enterprise Container Monitor")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::White)));
    
    f.render_widget(header, area);
}

fn render_container_table(
    f: &mut Frame,
    area: Rect,
    containers: &[ContainerStats],
    selected: usize,
) {
    let header_cells = ["Container", "Status", "CPU %", "Memory", "Network RX", "Network TX"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows = containers.iter().enumerate().map(|(i, container)| {
        let status_color = match container.status.as_str() {
            "running" => Color::Green,
            "unavailable" => Color::Yellow,
            _ => Color::Red,
        };

        let cpu_color = if container.cpu_usage > 80.0 {
            Color::Red
        } else if container.cpu_usage > 50.0 {
            Color::Yellow
        } else {
            Color::Green
        };

        let mem_color = if container.memory_percent() > 80.0 {
            Color::Red
        } else if container.memory_percent() > 50.0 {
            Color::Yellow
        } else {
            Color::Green
        };

        let cells = vec![
            Cell::from(container.name.clone()),
            Cell::from(container.status.clone()).style(Style::default().fg(status_color)),
            Cell::from(format!("{:.2}%", container.cpu_usage)).style(Style::default().fg(cpu_color)),
            Cell::from(format!(
                "{} / {} ({:.1}%)",
                ContainerStats::format_bytes(container.memory_usage),
                ContainerStats::format_bytes(container.memory_limit),
                container.memory_percent()
            ))
            .style(Style::default().fg(mem_color)),
            Cell::from(ContainerStats::format_bytes(container.network_rx)),
            Cell::from(ContainerStats::format_bytes(container.network_tx)),
        ];

        let style = if i == selected {
            Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        Row::new(cells).height(1).style(style)
    });

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(20),
            Constraint::Percentage(15),
            Constraint::Percentage(10),
            Constraint::Percentage(25),
            Constraint::Percentage(15),
            Constraint::Percentage(15),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Containers (↑/↓ to select)")
            .border_style(Style::default().fg(Color::White)),
    );

    f.render_widget(table, area);
}

fn render_graphs(
    f: &mut Frame,
    area: Rect,
    containers: &[ContainerStats],
    selected: usize,
) {
    if selected >= containers.len() {
        return;
    }

    let container = &containers[selected];
    
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(area);

    // CPU graph
    let cpu_data: Vec<u64> = container
        .cpu_history
        .iter()
        .map(|&v| v as u64)
        .collect();

    let cpu_sparkline = Sparkline::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("CPU History - {}", container.name)),
        )
        .data(&cpu_data)
        .style(Style::default().fg(Color::Cyan))
        .max(100);

    f.render_widget(cpu_sparkline, chunks[0]);

    // Memory graph
    let mem_data: Vec<u64> = container
        .memory_history
        .iter()
        .map(|&v| (v / 1024 / 1024)) // Convert to MB
        .collect();

    let max_mem = container.memory_limit / 1024 / 1024;

    let mem_sparkline = Sparkline::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Memory History (MB) - {}", container.name)),
        )
        .data(&mem_data)
        .style(Style::default().fg(Color::Green))
        .max(max_mem);

    f.render_widget(mem_sparkline, chunks[1]);
}

fn render_footer(f: &mut Frame, area: Rect) {
    let footer_text = vec![
        Span::raw("Controls: "),
        Span::styled("↑/↓", Style::default().fg(Color::Yellow)),
        Span::raw(" Navigate | "),
        Span::styled("q", Style::default().fg(Color::Yellow)),
        Span::raw(" Quit | "),
        Span::styled("r", Style::default().fg(Color::Yellow)),
        Span::raw(" Refresh"),
    ];

    let footer = Paragraph::new(Line::from(footer_text))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::White)));

    f.render_widget(footer, area);
}
