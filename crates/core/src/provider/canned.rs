use super::{AiContext, AiProvider};
use crate::schema::{validate, AiReply};
use async_trait::async_trait;
use serde_json::Value;

pub struct CannedProvider {
    data: Value,
}

impl CannedProvider {
    pub fn new() -> Self {
        let data: Value = serde_json::from_str(include_str!("../../data/canned/replies.json"))
            .expect("canned replies must be valid json");
        Self { data }
    }
}

impl Default for CannedProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AiProvider for CannedProvider {
    async fn next(&mut self, ctx: &AiContext) -> Result<AiReply, String> {
        let key = ctx.act.clamp(1, 5).to_string();
        let lines = self.data["acts"][&key].as_array().ok_or("no replies for act")?;
        let idx = (ctx.turn as usize) % lines.len();
        let raw = serde_json::to_string(&lines[idx]).map_err(|e| e.to_string())?;
        validate(&raw)
    }
}
