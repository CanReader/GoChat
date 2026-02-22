use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

use crate::action::Action;
use crate::protocol::Envelope;

pub struct WsClient;

impl WsClient {
    pub async fn connect(
        ws_url: &str,
        token: &str,
        action_tx: mpsc::UnboundedSender<Action>,
    ) -> Result<mpsc::UnboundedSender<Envelope>> {
        let url = format!("{}/ws?token={}", ws_url, token);
        let (ws_stream, _) = connect_async(&url)
            .await
            .context("Failed to connect WebSocket")?;

        let (mut write, mut read) = ws_stream.split();
        let (ws_tx, mut ws_rx) = mpsc::unbounded_channel::<Envelope>();

        // Read task: WS -> Action channel
        let atx = action_tx.clone();
        tokio::spawn(async move {
            while let Some(msg) = read.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        if let Ok(env) = serde_json::from_str::<Envelope>(&text) {
                            let _ = atx.send(Action::WsMessage(env));
                        }
                    }
                    Ok(Message::Close(_)) | Err(_) => {
                        let _ = atx.send(Action::Disconnected);
                        break;
                    }
                    _ => {}
                }
            }
        });

        // Write task: Envelope channel -> WS
        tokio::spawn(async move {
            while let Some(env) = ws_rx.recv().await {
                if let Ok(json) = serde_json::to_string(&env) {
                    if write.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
            }
        });

        let _ = action_tx.send(Action::Connected);
        Ok(ws_tx)
    }
}
