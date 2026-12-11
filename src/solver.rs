use async_openai::{
    Client,
    config::OpenAIConfig,
    types::chat::{ChatCompletionRequestUserMessage, CreateChatCompletionRequestArgs},
};

pub struct Solver {
    client: Client,
}

impl Solver {
    pub fn new(url: String, key: String) -> Self {
        let cfg = OpenAIConfig::new().with_api_base(url).with_key(key);
        return Self { client: Client };
    }
    pub fn ask_text(&self) -> String {
        todo!()
    }

    pub fn ask_img(&self) -> String {
        todo!()
    }
}
