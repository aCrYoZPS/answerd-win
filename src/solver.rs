use crate::errors::SolverError;

use anyhow::Result;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
#[serde(untagged)]
enum Content<'a> {
    Text(&'a str),
    #[allow(dead_code)]
    Parts(Vec<Part<'a>>),
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[allow(dead_code)]
enum Part<'a> {
    Text { text: &'a str },
    ImageUrl { image_url: ImageUrl },
}

#[derive(Serialize)]
#[allow(dead_code)]
struct ImageUrl {
    url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<&'static str>,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: Content<'a>,
}

#[derive(Serialize)]
struct Tool {
    #[serde(rename = "type")]
    kind: &'static str,
}

#[derive(Serialize)]
struct Thinking {
    #[serde(rename = "type")]
    kind: &'static str,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    stream: bool,
    thinking: Thinking,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<Tool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Deserialize, Debug)]
struct ChatResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize, Debug)]
struct Choice {
    message: RespMessage,
    finish_reason: Option<String>,
}

#[derive(Deserialize, Debug)]
struct RespMessage {
    content: Option<String>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct Usage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

pub const DEFAULT_MODEL: &str = "deepseek-flash";
pub const DEFAULT_SYSTEM_PROMPT: &str = "Ты — проверяющий тестовых заданий. На вход подаётся вопрос и варианты ответа. Отвечай ТОЛЬКО номером(ами) правильного варианта(ов). Если правильных вариантов несколько, перечисли их подряд, например: 1, 34, 124 или 13. Не выводи никакой другой текст, пояснения, слова, разметку или пунктуацию — только цифры";

pub struct SolverConfig {
    pub url: String,
    pub key: String,
    pub system_prompt: String,
    pub timeout: Duration,
    pub model: Option<String>,
    pub thinking: bool,
    pub web_search: bool,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

pub struct Solver {
    client: Client,
    cfg: SolverConfig,
}

pub struct Reply {
    pub content: String,
    pub prompt_tokens: Option<u32>,
    pub finish_reason: Option<String>,
}

impl Solver {
    pub fn new(cfg: SolverConfig) -> Self {
        let client = Client::builder()
            .timeout(cfg.timeout)
            .build()
            .expect("http client can't be built");
        Self { client, cfg }
    }
    fn prompt(&self, msg: Message) -> Result<Reply, SolverError> {
        let req = ChatRequest {
            model: self.cfg.model.as_deref().unwrap_or(DEFAULT_MODEL),
            messages: vec![
                Message {
                    role: "system",
                    content: Content::Text(&self.cfg.system_prompt),
                },
                msg,
            ],
            thinking: Thinking {
                kind: if self.cfg.thinking {
                    "enabled"
                } else {
                    "disabled"
                },
            },
            tools: self.cfg.web_search.then(|| {
                vec![Tool {
                    kind: "deepseek_web_search",
                }]
            }),
            stream: false,
            temperature: self.cfg.temperature,
            max_tokens: self.cfg.max_tokens,
        };

        let resp = self
            .client
            .post(&self.cfg.url)
            .bearer_auth(&self.cfg.key)
            .json(&req)
            .send()?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().unwrap_or_default();
            return Err(SolverError::Api {
                status: status.as_u16(),
                body,
            });
        }

        let parsed: ChatResponse = resp.json()?;
        let prompt_tokens = parsed.usage.as_ref().map(|u| u.prompt_tokens);
        let choice = parsed
            .choices
            .into_iter()
            .next()
            .ok_or(SolverError::EmptyResponse)?;
        Ok(Reply {
            content: choice.message.content.ok_or(SolverError::EmptyResponse)?,
            prompt_tokens,
            finish_reason: choice.finish_reason,
        })
    }

    pub fn ask_text(&self, prompt: String) -> Result<String, SolverError> {
        let message = Message {
            role: "user",
            content: Content::Text(&prompt),
        };
        self.prompt(message).map(|r| r.content)
    }

    pub fn ask_img(&self, img_base64: String) -> Result<String, SolverError> {
        self.ask_img_reply(img_base64).map(|r| r.content)
    }

    pub fn ask_img_reply(&self, img_base64: String) -> Result<Reply, SolverError> {
        let message = Message {
            role: "user",
            content: Content::Parts(vec![Part::ImageUrl {
                image_url: ImageUrl {
                    url: img_base64,
                    detail: None,
                },
            }]),
        };

        self.prompt(message)
    }
}
