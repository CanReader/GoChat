pub struct Config {
    pub server_url: String,
    pub ws_url: String,
}

impl Default for Config {
    fn default() -> Self {
        let host = std::env::var("GOCHAT_HOST").unwrap_or_else(|_| "localhost".to_string());
        let port = std::env::var("GOCHAT_PORT").unwrap_or_else(|_| "1919".to_string());
        Self {
            server_url: format!("http://{}:{}", host, port),
            ws_url: format!("ws://{}:{}", host, port),
        }
    }
}
