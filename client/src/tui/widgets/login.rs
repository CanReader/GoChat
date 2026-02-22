use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::state::{AppState, LoginField};

pub fn render(f: &mut Frame, state: &AppState) {
    let area = f.area();

    // Center the login box
    let popup = centered_rect(50, 60, area);
    f.render_widget(Clear, popup);

    let title = if state.is_registering {
        " Register "
    } else {
        " Login "
    };

    let block = Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(popup);
    f.render_widget(block, popup);

    let chunks = Layout::vertical([
        Constraint::Length(3), // Logo
        Constraint::Length(1), // Spacer
        Constraint::Length(3), // Username
        Constraint::Length(3), // Password
        Constraint::Length(1), // Spacer
        Constraint::Length(3), // Button
        Constraint::Length(2), // Help
        Constraint::Min(0),
    ])
    .split(inner);

    // Logo
    let logo = Paragraph::new("GoChat")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center);
    f.render_widget(logo, chunks[0]);

    // Username field
    let username_style = if state.login_field == LoginField::Username {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };
    let username = Paragraph::new(state.login_username.as_str())
        .block(
            Block::default()
                .title(" Username ")
                .borders(Borders::ALL)
                .border_style(username_style),
        )
        .style(Style::default().fg(Color::White));
    f.render_widget(username, chunks[2]);

    // Password field
    let password_style = if state.login_field == LoginField::Password {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };
    let masked: String = "*".repeat(state.login_password.len());
    let password = Paragraph::new(masked.as_str())
        .block(
            Block::default()
                .title(" Password ")
                .borders(Borders::ALL)
                .border_style(password_style),
        )
        .style(Style::default().fg(Color::White));
    f.render_widget(password, chunks[3]);

    // Cursor
    match state.login_field {
        LoginField::Username => {
            f.set_cursor_position((
                chunks[2].x + state.login_username.len() as u16 + 1,
                chunks[2].y + 1,
            ));
        }
        LoginField::Password => {
            f.set_cursor_position((
                chunks[3].x + state.login_password.len() as u16 + 1,
                chunks[3].y + 1,
            ));
        }
    }

    // Action button
    let btn_text = if state.is_registering {
        "[Enter] Register"
    } else {
        "[Enter] Login"
    };
    let button = Paragraph::new(btn_text)
        .style(
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center);
    f.render_widget(button, chunks[5]);

    // Help
    let help_text = if state.is_registering {
        "[F1] Switch to Login  |  [Tab] Switch field  |  [Ctrl+C] Quit"
    } else {
        "[F1] Switch to Register  |  [Tab] Switch field  |  [Ctrl+C] Quit"
    };
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    f.render_widget(help, chunks[6]);

    // Status
    if !state.status_message.is_empty() {
        let status_area = Rect {
            x: area.x,
            y: area.height.saturating_sub(1),
            width: area.width,
            height: 1,
        };
        let status = Paragraph::new(Line::from(vec![Span::styled(
            &state.status_message,
            Style::default().fg(Color::Red),
        )]))
        .alignment(Alignment::Center);
        f.render_widget(status, status_area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup_layout[1])[1]
}
