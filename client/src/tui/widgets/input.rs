use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::state::AppState;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    // Typing indicator (1 line above input)
    let typing = state.current_typing();
    if !typing.is_empty() {
        let typing_area = Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: 1,
        };
        let typing_text = if typing.len() == 1 {
            format!("  {} is typing...", typing[0])
        } else {
            format!(
                "  {} are typing...",
                typing.join(", ")
            )
        };
        let typing_widget = Paragraph::new(Line::from(Span::styled(
            typing_text,
            Style::default().fg(Color::DarkGray),
        )));
        f.render_widget(typing_widget, typing_area);
    }

    // Input box
    let input_area = Rect {
        x: area.x,
        y: area.y + 1,
        width: area.width,
        height: area.height.saturating_sub(1),
    };

    let input = Paragraph::new(state.input.as_str())
        .block(
            Block::default()
                .title(" Message ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(80, 80, 100))),
        )
        .style(Style::default().fg(Color::White));

    f.render_widget(input, input_area);

    // Cursor
    f.set_cursor_position((
        input_area.x + state.cursor_pos as u16 + 1,
        input_area.y + 1,
    ));
}
