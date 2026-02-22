use std::io;

use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::sync::mpsc;

use crate::action::Action;
use crate::config::Config;
use crate::network::{client::WsClient, http::HttpClient};
use crate::protocol::*;
use crate::state::*;
use crate::tui::ui;

pub struct App {
    state: AppState,
    config: Config,
    action_tx: mpsc::UnboundedSender<Action>,
    action_rx: mpsc::UnboundedReceiver<Action>,
    ws_tx: Option<mpsc::UnboundedSender<Envelope>>,
    http: HttpClient,
}

impl App {
    pub fn new() -> Self {
        let config = Config::default();
        let (action_tx, action_rx) = mpsc::unbounded_channel();
        let http = HttpClient::new(&config.server_url);

        Self {
            state: AppState::new(),
            config,
            action_tx,
            action_rx,
            ws_tx: None,
            http,
        }
    }

    pub async fn run(&mut self) -> anyhow::Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let result = self.main_loop(&mut terminal).await;

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        result
    }

    async fn main_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> anyhow::Result<()> {
        loop {
            // Draw
            terminal.draw(|f| ui::draw(f, &self.state))?;

            // Poll for events
            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    self.handle_key(key.code, key.modifiers);
                }
            }

            // Process actions
            while let Ok(action) = self.action_rx.try_recv() {
                if self.process_action(action).await? {
                    return Ok(());
                }
            }
        }
    }

    fn handle_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        match self.state.screen {
            Screen::Login => self.handle_login_key(code, modifiers),
            Screen::Chat => self.handle_chat_key(code, modifiers),
        }
    }

    fn handle_login_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
            let _ = self.action_tx.send(Action::Quit);
            return;
        }

        match code {
            KeyCode::Tab => {
                self.state.login_field = match self.state.login_field {
                    LoginField::Username => LoginField::Password,
                    LoginField::Password => LoginField::Username,
                };
            }
            KeyCode::Enter => {
                let username = self.state.login_username.clone();
                let password = self.state.login_password.clone();
                if self.state.is_registering {
                    let _ = self.action_tx.send(Action::Register(username, password));
                } else {
                    let _ = self.action_tx.send(Action::Login(username, password));
                }
            }
            KeyCode::F(1) => {
                self.state.is_registering = !self.state.is_registering;
                self.state.status_message = if self.state.is_registering {
                    "Register a new account".to_string()
                } else {
                    "Login to your account".to_string()
                };
            }
            KeyCode::Backspace => {
                match self.state.login_field {
                    LoginField::Username => {
                        self.state.login_username.pop();
                    }
                    LoginField::Password => {
                        self.state.login_password.pop();
                    }
                }
            }
            KeyCode::Char(c) => {
                match self.state.login_field {
                    LoginField::Username => self.state.login_username.push(c),
                    LoginField::Password => self.state.login_password.push(c),
                }
            }
            _ => {}
        }
    }

    fn handle_chat_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        if modifiers.contains(KeyModifiers::CONTROL) {
            match code {
                KeyCode::Char('c') | KeyCode::Char('q') => {
                    let _ = self.action_tx.send(Action::Quit);
                }
                KeyCode::Char('m') => {
                    let _ = self.action_tx.send(Action::ToggleMembers);
                }
                KeyCode::Char('n') => {
                    // Prompt for room name via input
                    self.state.status_message = "Type room name and press Enter to create".to_string();
                    self.state.input = "/create ".to_string();
                    self.state.cursor_pos = self.state.input.len();
                }
                KeyCode::Char('r') => {
                    let _ = self.action_tx.send(Action::RefreshRooms);
                }
                _ => {}
            }
            return;
        }

        if modifiers.contains(KeyModifiers::ALT) {
            match code {
                KeyCode::Up => {
                    let _ = self.action_tx.send(Action::PrevRoom);
                }
                KeyCode::Down => {
                    let _ = self.action_tx.send(Action::NextRoom);
                }
                _ => {}
            }
            return;
        }

        match code {
            KeyCode::Enter => {
                if !self.state.input.is_empty() {
                    let input = self.state.input.clone();
                    self.state.input.clear();
                    self.state.cursor_pos = 0;

                    // Handle commands
                    if let Some(name) = input.strip_prefix("/create ") {
                        let _ = self
                            .action_tx
                            .send(Action::CreateRoom(name.trim().to_string()));
                    } else if let Some(id) = input.strip_prefix("/join ") {
                        let _ = self
                            .action_tx
                            .send(Action::JoinRoom(id.trim().to_string()));
                    } else if input == "/leave" {
                        if let Some(ref id) = self.state.current_room_id {
                            let _ = self.action_tx.send(Action::LeaveRoom(id.clone()));
                        }
                    } else if input == "/rooms" {
                        let _ = self.action_tx.send(Action::RefreshRooms);
                    } else {
                        let _ = self.action_tx.send(Action::SendMessage(input));
                    }
                }
            }
            KeyCode::Backspace => {
                if self.state.cursor_pos > 0 {
                    self.state.input.remove(self.state.cursor_pos - 1);
                    self.state.cursor_pos -= 1;
                }
            }
            KeyCode::Left => {
                if self.state.cursor_pos > 0 {
                    self.state.cursor_pos -= 1;
                }
            }
            KeyCode::Right => {
                if self.state.cursor_pos < self.state.input.len() {
                    self.state.cursor_pos += 1;
                }
            }
            KeyCode::Home => {
                self.state.cursor_pos = 0;
            }
            KeyCode::End => {
                self.state.cursor_pos = self.state.input.len();
            }
            KeyCode::PageUp => {
                self.state.message_scroll = self.state.message_scroll.saturating_add(5);
            }
            KeyCode::PageDown => {
                self.state.message_scroll = self.state.message_scroll.saturating_sub(5);
            }
            KeyCode::Char(c) => {
                self.state.input.insert(self.state.cursor_pos, c);
                self.state.cursor_pos += 1;
                // Typing indicator
                let _ = self.action_tx.send(Action::StartTyping);
            }
            _ => {}
        }
    }

    async fn process_action(&mut self, action: Action) -> anyhow::Result<bool> {
        match action {
            Action::Quit => return Ok(true),

            Action::Login(username, password) => {
                self.state.status_message = "Logging in...".to_string();
                let http = HttpClient::new(&self.config.server_url);
                let tx = self.action_tx.clone();
                tokio::spawn(async move {
                    match http.login(&username, &password).await {
                        Ok(resp) => {
                            let _ = tx.send(Action::AuthSuccess(resp));
                        }
                        Err(e) => {
                            let _ = tx.send(Action::AuthError(e.to_string()));
                        }
                    }
                });
            }

            Action::Register(username, password) => {
                self.state.status_message = "Registering...".to_string();
                let http = HttpClient::new(&self.config.server_url);
                let tx = self.action_tx.clone();
                tokio::spawn(async move {
                    match http.register(&username, &password).await {
                        Ok(resp) => {
                            let _ = tx.send(Action::AuthSuccess(resp));
                        }
                        Err(e) => {
                            let _ = tx.send(Action::AuthError(e.to_string()));
                        }
                    }
                });
            }

            Action::AuthSuccess(resp) => {
                self.state.auth_token = Some(resp.token.clone());
                self.state.user_id = Some(resp.user_id.clone());
                self.state.username = Some(resp.username.clone());
                self.state.screen = Screen::Chat;
                self.state.status_message = format!("Welcome, {}!", resp.username);

                // Connect WebSocket
                let ws_url = self.config.ws_url.clone();
                let token = resp.token.clone();
                let tx = self.action_tx.clone();
                match WsClient::connect(&ws_url, &token, tx).await {
                    Ok(ws_tx) => {
                        self.ws_tx = Some(ws_tx);
                        // Request room list
                        let _ = self.action_tx.send(Action::RefreshRooms);
                    }
                    Err(e) => {
                        self.state.status_message = format!("WS connect failed: {}", e);
                    }
                }
            }

            Action::AuthError(msg) => {
                self.state.status_message = msg;
            }

            Action::Connected => {
                self.state.connected = true;
                self.state.status_message = "Connected".to_string();
            }

            Action::Disconnected => {
                self.state.connected = false;
                self.state.status_message = "Disconnected from server".to_string();
                self.ws_tx = None;
            }

            Action::SendMessage(content) => {
                if let (Some(ref ws_tx), Some(ref room_id)) =
                    (&self.ws_tx, &self.state.current_room_id)
                {
                    let env = Envelope::new(
                        types::CHAT_SEND,
                        ChatSend {
                            room_id: room_id.clone(),
                            content,
                        },
                    );
                    let _ = ws_tx.send(env);
                    // Stop typing
                    let _ = self.action_tx.send(Action::StopTyping);
                } else {
                    self.state.status_message = "Join a room first".to_string();
                }
            }

            Action::CreateRoom(name) => {
                if let Some(ref ws_tx) = self.ws_tx {
                    let env = Envelope::new(types::ROOM_CREATE, RoomCreate { name });
                    let _ = ws_tx.send(env);
                }
            }

            Action::JoinRoom(room_id) => {
                if let Some(ref ws_tx) = self.ws_tx {
                    let env = Envelope::new(types::ROOM_JOIN, RoomJoin { room_id });
                    let _ = ws_tx.send(env);
                }
            }

            Action::LeaveRoom(room_id) => {
                if let Some(ref ws_tx) = self.ws_tx {
                    let env = Envelope::new(types::ROOM_LEAVE, RoomLeave { room_id });
                    let _ = ws_tx.send(env);
                }
            }

            Action::SelectRoom(room_id) => {
                self.state.current_room_id = Some(room_id.clone());
                self.state.message_scroll = 0;
                // Join the room on the server (idempotent) so we're in the Hub's broadcast list
                if let Some(ref ws_tx) = self.ws_tx {
                    let env = Envelope::new(
                        types::ROOM_JOIN,
                        RoomJoin {
                            room_id: room_id.clone(),
                        },
                    );
                    let _ = ws_tx.send(env);
                }
            }

            Action::RefreshRooms => {
                if let Some(ref ws_tx) = self.ws_tx {
                    let env = Envelope::new(types::ROOM_LIST, serde_json::Value::Null);
                    let _ = ws_tx.send(env);
                }
            }

            Action::RequestHistory => {
                if let (Some(ref ws_tx), Some(ref room_id)) =
                    (&self.ws_tx, &self.state.current_room_id)
                {
                    let env = Envelope::new(
                        types::CHAT_HISTORY,
                        ChatHistory {
                            room_id: room_id.clone(),
                            before: None,
                            limit: Some(50),
                        },
                    );
                    let _ = ws_tx.send(env);
                }
            }

            Action::RequestMembers => {
                if let (Some(ref ws_tx), Some(ref room_id)) =
                    (&self.ws_tx, &self.state.current_room_id)
                {
                    let env = Envelope::new(
                        types::ROOM_MEMBERS,
                        RoomMembers {
                            room_id: room_id.clone(),
                        },
                    );
                    let _ = ws_tx.send(env);
                }
            }

            Action::ToggleMembers => {
                self.state.show_members = !self.state.show_members;
                if self.state.show_members {
                    let _ = self.action_tx.send(Action::RequestMembers);
                }
            }

            Action::NextRoom => {
                if !self.state.rooms.is_empty() {
                    self.state.selected_room_idx =
                        (self.state.selected_room_idx + 1) % self.state.rooms.len();
                    let room_id = self.state.rooms[self.state.selected_room_idx].id.clone();
                    let _ = self.action_tx.send(Action::SelectRoom(room_id));
                }
            }

            Action::PrevRoom => {
                if !self.state.rooms.is_empty() {
                    self.state.selected_room_idx = if self.state.selected_room_idx == 0 {
                        self.state.rooms.len() - 1
                    } else {
                        self.state.selected_room_idx - 1
                    };
                    let room_id = self.state.rooms[self.state.selected_room_idx].id.clone();
                    let _ = self.action_tx.send(Action::SelectRoom(room_id));
                }
            }

            Action::ScrollUp => {
                self.state.message_scroll = self.state.message_scroll.saturating_add(5);
            }

            Action::ScrollDown => {
                self.state.message_scroll = self.state.message_scroll.saturating_sub(5);
            }

            Action::StartTyping => {
                if !self.state.is_typing {
                    self.state.is_typing = true;
                    if let (Some(ref ws_tx), Some(ref room_id)) =
                        (&self.ws_tx, &self.state.current_room_id)
                    {
                        let env = Envelope::new(
                            types::PRESENCE_TYPING,
                            TypingIndicator {
                                room_id: room_id.clone(),
                                user_id: String::new(),
                                username: String::new(),
                                typing: true,
                            },
                        );
                        let _ = ws_tx.send(env);
                    }
                }
            }

            Action::StopTyping => {
                if self.state.is_typing {
                    self.state.is_typing = false;
                    if let (Some(ref ws_tx), Some(ref room_id)) =
                        (&self.ws_tx, &self.state.current_room_id)
                    {
                        let env = Envelope::new(
                            types::PRESENCE_TYPING,
                            TypingIndicator {
                                room_id: room_id.clone(),
                                user_id: String::new(),
                                username: String::new(),
                                typing: false,
                            },
                        );
                        let _ = ws_tx.send(env);
                    }
                }
            }

            Action::WsMessage(env) => {
                self.handle_ws_message(env);
            }

            Action::Error(msg) => {
                self.state.status_message = msg;
            }

            _ => {}
        }

        Ok(false)
    }

    fn handle_ws_message(&mut self, env: Envelope) {
        match env.msg_type.as_str() {
            types::CHAT_MESSAGE => {
                if let Ok(msg) = serde_json::from_value::<ChatMessage>(env.payload) {
                    let room_id = msg.room_id.clone();
                    self.state
                        .messages
                        .entry(room_id)
                        .or_default()
                        .push(msg);
                    self.state.message_scroll = 0; // Auto-scroll on new message
                }
            }

            types::CHAT_EDITED => {
                if let Ok(msg) = serde_json::from_value::<ChatMessage>(env.payload) {
                    if let Some(messages) = self.state.messages.get_mut(&msg.room_id) {
                        if let Some(existing) = messages.iter_mut().find(|m| m.id == msg.id) {
                            existing.content = msg.content;
                            existing.edited_at = msg.edited_at;
                        }
                    }
                }
            }

            types::CHAT_HISTORY_RESPONSE => {
                if let Ok(resp) = serde_json::from_value::<ChatHistoryResponse>(env.payload) {
                    self.state
                        .messages
                        .insert(resp.room_id, resp.messages);
                }
            }

            types::ROOM_CREATED | types::ROOM_JOINED => {
                if let Ok(room) = serde_json::from_value::<RoomInfo>(env.payload) {
                    let room_id = room.id.clone();
                    let room_name = room.name.clone();
                    // Add to rooms if not already present
                    if !self.state.rooms.iter().any(|r| r.id == room_id) {
                        self.state.rooms.push(room);
                    }
                    // Auto-select
                    self.state.current_room_id = Some(room_id.clone());
                    self.state.selected_room_idx = self
                        .state
                        .rooms
                        .iter()
                        .position(|r| r.id == room_id)
                        .unwrap_or(0);
                    self.state.status_message = format!("Joined #{}", room_name);
                    let _ = self.action_tx.send(Action::RequestHistory);
                    let _ = self.action_tx.send(Action::RequestMembers);
                }
            }

            types::ROOM_LEFT => {
                if let Ok(req) = serde_json::from_value::<RoomLeave>(env.payload) {
                    self.state.rooms.retain(|r| r.id != req.room_id);
                    if self.state.current_room_id.as_deref() == Some(&req.room_id) {
                        self.state.current_room_id = self.state.rooms.first().map(|r| r.id.clone());
                        self.state.selected_room_idx = 0;
                    }
                    self.state.status_message = "Left room".to_string();
                }
            }

            types::ROOM_LIST_RESPONSE => {
                if let Ok(resp) = serde_json::from_value::<RoomListResponse>(env.payload) {
                    self.state.rooms = resp.rooms;
                    if self.state.current_room_id.is_none() && !self.state.rooms.is_empty() {
                        let room_id = self.state.rooms[0].id.clone();
                        let _ = self.action_tx.send(Action::SelectRoom(room_id));
                    }
                }
            }

            types::ROOM_MEMBERS_RESPONSE => {
                if let Ok(resp) = serde_json::from_value::<RoomMembersResponse>(env.payload) {
                    self.state.members.insert(resp.room_id, resp.members);
                }
            }

            types::PRESENCE_ONLINE | types::PRESENCE_OFFLINE => {
                if let Ok(update) = serde_json::from_value::<PresenceUpdate>(env.payload) {
                    if let Some(members) = self.state.members.get_mut(&update.room_id) {
                        if let Some(m) = members.iter_mut().find(|m| m.user_id == update.user_id) {
                            m.online = update.online;
                        } else if update.online {
                            members.push(MemberInfo {
                                user_id: update.user_id,
                                username: update.username,
                                online: true,
                            });
                        }
                    }
                }
            }

            types::PRESENCE_TYPING => {
                if let Ok(indicator) = serde_json::from_value::<TypingIndicator>(env.payload) {
                    let typing = self
                        .state
                        .typing_users
                        .entry(indicator.room_id)
                        .or_default();
                    if indicator.typing {
                        if !typing.contains(&indicator.username) {
                            typing.push(indicator.username);
                        }
                    } else {
                        typing.retain(|u| *u != indicator.username);
                    }
                }
            }

            types::SYSTEM_ERROR => {
                if let Ok(err) = serde_json::from_value::<SystemError>(env.payload) {
                    self.state.status_message = format!("Error: {}", err.message);
                }
            }

            types::SYSTEM_PONG => {
                // Keepalive response, ignore
            }

            _ => {}
        }
    }
}
