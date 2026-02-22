use ratatui::{
    layout::{Constraint, Layout},
    Frame,
};

use crate::state::{AppState, Screen};
use super::widgets;

pub fn draw(f: &mut Frame, state: &AppState) {
    match state.screen {
        Screen::Login => {
            widgets::login::render(f, state);
        }
        Screen::Chat => {
            draw_chat(f, state);
        }
    }
}

fn draw_chat(f: &mut Frame, state: &AppState) {
    let main_layout = Layout::vertical([
        Constraint::Length(1),  // Status bar
        Constraint::Min(5),    // Main content
        Constraint::Length(4), // Typing indicator + Input
    ])
    .split(f.area());

    // Status bar
    widgets::status_bar::render(f, main_layout[0], state);

    // Main content: [Room list | Messages | Members(optional)]
    let mut constraints = vec![
        Constraint::Length(20), // Room list
        Constraint::Min(20),   // Messages
    ];
    if state.show_members {
        constraints.push(Constraint::Length(20)); // Members
    }

    let content_layout = Layout::horizontal(constraints).split(main_layout[1]);

    widgets::room_list::render(f, content_layout[0], state);
    widgets::messages::render(f, content_layout[1], state);
    if state.show_members {
        widgets::members::render(f, content_layout[2], state);
    }

    // Input area
    widgets::input::render(f, main_layout[2], state);
}
