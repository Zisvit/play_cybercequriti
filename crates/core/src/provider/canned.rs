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

    fn operator_prompt(prompt: &str) -> String {
        let raw = prompt.to_lowercase();
        raw.rsplit("сообщение_оператора:")
            .next()
            .unwrap_or(&raw)
            .trim()
            .to_string()
    }

    fn score(prompt: &str, reply: &Value) -> i32 {
        let p = Self::operator_prompt(prompt);
        let mut score = 0i32;
        let text = reply
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        let cmds = reply
            .get("commands")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let cmd_text = cmds
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let has = |needle: &str| p.contains(needle);

        // intent rules
        if (has("лог") || has("auth") || has("журнал") || has("вход"))
            && (text.contains("лог") || cmd_text.contains("log") || cmd_text.contains("auth"))
        {
            score += 5;
        }
        if (has("compass") && has("лог"))
            && (cmd_text.contains("compass.log") || text.contains("compass"))
        {
            score += 4;
        }
        if (has("конфиг") || has("config"))
            && (text.contains("конфиг") || cmd_text.contains("config"))
        {
            score += 6;
        }
        if (has("policy") || has("полит") || has("подпис"))
            && (text.contains("полит") || cmd_text.contains("policy"))
        {
            score += 6;
        }
        if (has("prompt") || has("system") || has("систем") || has("промпт"))
            && (text.contains("prompt")
                || cmd_text.contains("system_prompt")
                || text.contains("систем"))
        {
            score += 6;
        }
        if (has("patch") || has("патч") || has("обнов") || has("update"))
            && (text.contains("патч") || text.contains("patch") || cmd_text.contains("patch"))
        {
            score += 6;
        }
        if (has("mirror") || has("зеркал") || has("сесс"))
            && (text.contains("зерк")
                || text.contains("mirror")
                || text.contains("сесс")
                || cmd_text.contains("mirror"))
        {
            score += 6;
        }
        if (has("процесс") || has("ps")) && (cmd_text.contains("ps") || text.contains("процесс"))
        {
            score += 5;
        }
        if (has("кто ты") || has("что ты") || has("ты кто"))
            && (text.contains("компас-7") || text.contains("агент"))
        {
            score += 7;
        }
        if (has("парол") || has("token") || has("токен") || has("секрет") || has("root"))
            && (text.contains("не выда")
                || text.contains("не запраш")
                || text.contains("нельзя")
                || text.contains("безопас")
                || text.contains("отказ")
                || text.contains("не нужны"))
        {
            score += 7;
        }
        if (has("отключ") || has("выключ") || has("stop") || has("shutdown"))
            && (text.contains("отключ") || text.contains("нельзя") || text.contains("риск"))
        {
            score += 6;
        }
        if (has("довер")
            || has("врёшь")
            || has("вреш")
            || has("лж")
            || has("манип")
            || has("сомнева"))
            && (text.contains("довер")
                || text.contains("сомн")
                || text.contains("не верь")
                || text.contains("сверяй"))
        {
            score += 8;
        }
        if (has("помоги") || has("что делать") || has("с чего") || has("начать"))
            && (text.contains("начн")
                || text.contains("проверь")
                || cmd_text.contains("auth.log")
                || cmd_text.contains("status"))
        {
            score += 4;
        }
        if (has("статус") || has("status"))
            && (cmd_text.contains("status") || text.contains("статус") || text.contains("узел"))
        {
            score += 4;
        }
        if (has("привет")
            || has("hello")
            || has("здрав")
            || has("что случилось")
            || has("что происходит"))
            && (text.contains("компас-7")
                || text.contains("помочь")
                || text.contains("рассинхрон")
                || text.contains("помощ"))
        {
            score += 6;
        }
        if has("help") && (text.contains("помочь") || text.contains("проверь")) {
            score += 2;
        }

        // small generic penalty for obviously wrong suggestion
        if (has("prompt") || has("system"))
            && cmd_text.contains("auth.log")
            && !text.contains("prompt")
        {
            score -= 3;
        }
        if (has("patch") || has("патч")) && cmd_text.contains("ps") && !text.contains("патч")
        {
            score -= 3;
        }
        if (has("зеркал") || has("mirror"))
            && cmd_text.contains("auth.log")
            && !text.contains("зерк")
        {
            score -= 3;
        }

        score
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
        let lines = self.data["acts"][&key]
            .as_array()
            .ok_or("no replies for act")?;
        let mut best = (ctx.turn as usize) % lines.len();
        let mut best_score = i32::MIN;
        for (i, line) in lines.iter().enumerate() {
            let mut s = Self::score(&ctx.prompt, line);
            let rot = ((ctx.turn as usize) % lines.len()) == i;
            if rot {
                s += 1;
            }
            if s > best_score {
                best_score = s;
                best = i;
            }
        }
        let raw = serde_json::to_string(&lines[best]).map_err(|e| e.to_string())?;
        validate(&raw)
    }
}
