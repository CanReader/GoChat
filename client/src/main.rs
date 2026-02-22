mod action;
mod app;
mod config;
mod error;
mod event;
mod network;
mod protocol;
mod state;
mod tui;

use app::App;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut app = App::new();
    app.run().await
}
