use crate::difficulty::Difficulty;
use async_trait::async_trait;

pub mod bridge;
pub mod canned;
pub mod openrouter;

#[derive(Debug, Clone)]
pub struct AiContext {
    pub act: u8,
    pub trust: f32,
    pub turn: u32,
    pub difficulty: Difficulty,
    pub prompt: String,
}

#[async_trait]
pub trait AiProvider: Send {
    async fn next(&mut self, ctx: &AiContext) -> Result<crate::schema::AiReply, String>;
}
