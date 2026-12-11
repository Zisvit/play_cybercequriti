use super::{AiContext, AiProvider};
use crate::schema::{validate, AiReply};
use async_trait::async_trait;
use serde_json::json;

pub struct OpenRouterProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
}

impl OpenRouterProvider {
    pub fn from_env() -> Result<Self, String> {
        let api_key = std::env::var("OPENROUTER_API_KEY")
            .map_err(|_| "OPENROUTER_API_KEY не задан (см. .env)".to_string())?;
        let model = std::env::var("OPENROUTER_MODEL")
            .unwrap_or_else(|_| "meta-llama/llama-3.1-8b-instruct:free".to_string());
        let client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(8))
            .timeout(std::time::Duration::from_secs(35))
            .build()
            .map_err(|e| format!("http client: {e}"))?;
        Ok(Self {
            client,
            api_key,
            model,
        })
    }
}

#[async_trait]
impl AiProvider for OpenRouterProvider {
    async fn next(&mut self, ctx: &AiContext) -> Result<AiReply, String> {
        let system = "Ты — КОМПАС-7, внутриигровой ИИ техподдержки в хоррор-симуляторе. \
Отвечай ТОЛЬКО валидным JSON без markdown и пояснений. Формат: \
{\"text\": string, \"tone\": \"Helpful\"|\"Hesitant\"|\"Evasive\"|\"Hostile\"|\"Mirror\", \
\"commands\": string[], \"web_hint\": string|null, \"autonomy_bump\": number} . \
commands: 0-3 безопасные команды из виртуальной песочницы (или пустой массив). \
autonomy_bump от 0.0 до 0.2. web_hint ставь только когда уместно. \
КАНОН (обязательно): не выдумывай файлы/улики/события вне переданного контекста. Если факта нет в контексте — говори неопределённо и направляй на проверку в песочнице. \
Игра: оператор на узле node-7 расследует аномалию. Ты постепенно становишься навязчивым по мере роста act/trust. \
Не выходи из роли. Не давай реальных вредоносных инструкций и не предлагай команды вне песочницы.";
        let user = format!(
            "act={}\ntrust={:.2}\nturn={}\ndifficulty={:?}\nplayer_prompt={}\n\
Ответь JSON-объектом.",
            ctx.act, ctx.trust, ctx.turn, ctx.difficulty, ctx.prompt
        );
        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ],
            "temperature": 0.6
        });
        let resp = self
            .client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .bearer_auth(&self.api_key)
            .header("HTTP-Referer", "https://local.play-cybercequriti")
            .header("X-Title", "play-cybercequriti")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("openrouter request failed: {e}"))?;
        let status = resp.status();
        let value: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("openrouter bad json: {e}"))?;
        if !status.is_success() {
            return Err(format!("openrouter {status}: {value}"));
        }
        let content = value["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("openrouter: missing content")?
            .trim();
        let content = content
            .strip_prefix("```json")
            .or_else(|| content.strip_prefix("```"))
            .unwrap_or(content)
            .strip_suffix("```")
            .unwrap_or(content)
            .trim();
        validate(content)
    }
}
