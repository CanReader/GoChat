use crate::protocol::{AuthRequest, AuthResponse};
use anyhow::{Context, Result};

pub struct HttpClient {
    client: reqwest::Client,
    base_url: String,
}

impl HttpClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.to_string(),
        }
    }

    pub async fn register(&self, username: &str, password: &str) -> Result<AuthResponse> {
        let resp = self
            .client
            .post(format!("{}/api/auth/register", self.base_url))
            .json(&AuthRequest {
                username: username.to_string(),
                password: password.to_string(),
            })
            .send()
            .await
            .context("Failed to connect to server")?;

        if !resp.status().is_success() {
            let body: serde_json::Value = resp.json().await.unwrap_or_default();
            let msg = body["error"]
                .as_str()
                .unwrap_or("Registration failed")
                .to_string();
            anyhow::bail!(msg);
        }

        resp.json().await.context("Failed to parse response")
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<AuthResponse> {
        let resp = self
            .client
            .post(format!("{}/api/auth/login", self.base_url))
            .json(&AuthRequest {
                username: username.to_string(),
                password: password.to_string(),
            })
            .send()
            .await
            .context("Failed to connect to server")?;

        if !resp.status().is_success() {
            let body: serde_json::Value = resp.json().await.unwrap_or_default();
            let msg = body["error"]
                .as_str()
                .unwrap_or("Login failed")
                .to_string();
            anyhow::bail!(msg);
        }

        resp.json().await.context("Failed to parse response")
    }
}
