use super::{AiContext, AiProvider};
use crate::schema::{validate, AiReply};
use async_trait::async_trait;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

pub enum Backend {
    Live,
    Local,
}

pub struct BridgeProvider {
    socket: String,
    backend: Backend,
}

impl BridgeProvider {
    pub fn new(socket: &str, backend: Backend) -> Self {
        Self {
            socket: socket.to_string(),
            backend,
        }
    }
}

#[async_trait]
impl AiProvider for BridgeProvider {
    async fn next(&mut self, ctx: &AiContext) -> Result<AiReply, String> {
        let mut stream = UnixStream::connect(&self.socket)
            .await
            .map_err(|e| format!("bridge unavailable: {e}"))?;
        let backend = match self.backend {
            Backend::Live => "live",
            Backend::Local => "local",
        };
        let req = serde_json::json!({
            "backend": backend,
            "act": ctx.act,
            "trust": ctx.trust,
            "turn": ctx.turn,
            "difficulty": format!("{:?}", ctx.difficulty),
            "prompt": ctx.prompt,
        })
        .to_string();
        stream
            .write_all(req.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        let mut buf = String::new();
        stream
            .read_to_string(&mut buf)
            .await
            .map_err(|e| e.to_string())?;
        validate(buf.trim())
    }
}
