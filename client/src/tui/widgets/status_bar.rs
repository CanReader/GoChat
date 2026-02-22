use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::state::AppState;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    let connected_indicator = if state.connected {
        Span::styled(" ● ", Style::default().fg(Color::Green))
    } else {
        Span::styled(" ● ", Style::default().fg(Color::Red))
    };

    let user_info = if let Some(ref username) = state.username {
        Span::styled(
            format!(" {} ", username),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(" not logged in ", Style::default().fg(Color::DarkGray))
    };

    let room_info = if let Some(room) = state.current_room() {
        Span::styled(
            format!(" #{} ", room.name),
            Style::default().fg(Color::Yellow),
        )
    } else {
        Span::styled(" no room ", Style::default().fg(Color::DarkGray))
    };

    let help = Span::styled(
        " Ctrl+N:New Room | Alt+↑↓:Switch | Ctrl+M:Members | Ctrl+Q:Quit ",
        Style::default().fg(Color::DarkGray),
    );

    let status_line = Line::from(vec![connected_indicator, user_info, room_info, help]);
    let status = Paragraph::new(status_line)
        .style(Style::default().bg(Color::Rgb(30, 30, 40)));

    f.render_widget(status, area);
}
