use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};

use crate::app::{App, ChatRole};

pub fn draw(frame: &mut Frame, app: &App) {
    let size = frame.area();

    // Top-level: main area + input bar
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(3)])
        .split(size);

    // Main area: chat (left) + sidebar (right)
    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(outer[0]);

    // Sidebar: tasks (top) + status (bottom)
    let sidebar = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(main[1]);

    draw_chat(frame, app, main[0]);
    draw_tasks(frame, app, sidebar[0]);
    draw_status(frame, app, sidebar[1]);
    draw_input(frame, app, outer[1]);
}

fn draw_chat(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().title(" Chat ").borders(Borders::ALL);
    let inner = block.inner(area);

    let mut lines: Vec<Line> = Vec::new();
    for entry in &app.chat_history {
        let (prefix, style) = match entry.role {
            ChatRole::User => ("You: ", Style::default().fg(Color::Green)),
            ChatRole::Ai => ("AI: ", Style::default().fg(Color::Cyan)),
            ChatRole::ToolCall => (
                "-> ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::DIM),
            ),
            ChatRole::ToolResult => (
                "<- ",
                Style::default().fg(Color::Blue).add_modifier(Modifier::DIM),
            ),
            ChatRole::System => ("** ", Style::default().fg(Color::Magenta)),
            ChatRole::Error => ("ERR: ", Style::default().fg(Color::Red)),
        };

        // Wrap long messages into multiple lines
        for (i, text_line) in entry.text.lines().enumerate() {
            let p = if i == 0 { prefix } else { "   " };
            lines.push(Line::from(vec![Span::styled(
                format!("{p}{text_line}"),
                style,
            )]));
        }
    }

    // Auto-scroll: show the last N lines that fit
    let visible_height = inner.height as usize;
    let scroll_offset = if app.chat_scroll > 0 {
        // Manual scroll: count from bottom
        let max_scroll = lines.len().saturating_sub(visible_height);
        max_scroll.saturating_sub(app.chat_scroll)
    } else {
        // Auto-scroll to bottom
        lines.len().saturating_sub(visible_height)
    };

    let para = Paragraph::new(lines)
        .block(block)
        .scroll((scroll_offset as u16, 0))
        .wrap(Wrap { trim: false });

    frame.render_widget(para, area);
}

fn draw_tasks(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().title(" Tasks ").borders(Borders::ALL);

    let tree = app.tasks.tree_view();
    let items: Vec<ListItem> = tree
        .iter()
        .map(|(depth, task)| {
            let indent = "  ".repeat(*depth);
            let style = match task.status {
                crate::tasks::TaskStatus::Active => Style::default().fg(Color::Yellow),
                crate::tasks::TaskStatus::Completed => Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::DIM),
                crate::tasks::TaskStatus::Failed => Style::default().fg(Color::Red),
                crate::tasks::TaskStatus::Pending => Style::default().fg(Color::White),
            };
            ListItem::new(Line::from(Span::styled(
                format!("{}{} {}", indent, task.status.indicator(), task.title),
                style,
            )))
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().title(" Status ").borders(Borders::ALL);

    let mut lines = Vec::new();
    if app.ai_busy {
        lines.push(Line::from(Span::styled(
            "AI: thinking...",
            Style::default().fg(Color::Yellow),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "AI: idle",
            Style::default().fg(Color::Green),
        )));
    }

    let timer_count = app.scheduler.count();
    if timer_count > 0 {
        lines.push(Line::from(format!("Timers: {timer_count} pending")));
    }

    if let Some(ref info) = app.status_info {
        lines.push(Line::from(info.as_str()));
    }

    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, area);
}

fn draw_input(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().title(" Input ").borders(Borders::ALL);
    let input = Paragraph::new(app.input_buffer.as_str()).block(block);
    frame.render_widget(input, area);

    // Place cursor at the end of input
    let inner = Block::default().borders(Borders::ALL).inner(area);
    let cursor_x = inner.x + app.input_buffer.len() as u16;
    let cursor_y = inner.y;
    frame.set_cursor_position((cursor_x.min(inner.x + inner.width - 1), cursor_y));
}
