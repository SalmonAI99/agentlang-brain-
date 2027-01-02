pub mod myfs;
pub mod brain;
pub mod tn;

use std::{env, fmt};
use reqwest::blocking::Client;
use serde_json::{json, Value};

const MISTRAL_CHAT_COMPLETIONS_URL: &str = "https://api.mistral.ai/v1/chat/completions";
const DEFAULT_MISTRAL_MODEL: &str = "mistral-small-latest";

#[derive(Clone, Copy, Debug)]
enum GeneratorBackend {
    Mistral,
    Stub,
}

#[derive(Clone)]
pub struct Generator {
    model: String,
    api_key: Option<String>,
    backend: GeneratorBackend,
    client: Client,
}

impl fmt::Debug for Generator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Generator")
            .field("model", &self.model)
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("backend", &self.backend)
            .finish()
    }
}

#[derive(Debug)]
pub enum GeneratorError {
    MissingApiKey,
    Request(String),
    Api { status: u16, message: String },
    InvalidResponse(String),
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingApiKey => write!(f, "MISTRAL_API_KEY is not set"),
            Self::Request(message) => write!(f, "LM request failed: {message}"),
            Self::Api { status, message } => {
                write!(f, "LM API returned HTTP {status}: {message}")
            }
            Self::InvalidResponse(message) => {
                write!(f, "LM returned an invalid response: {message}")
            }
        }
    }
}

impl std::error::Error for GeneratorError {}

fn request_error(error: reqwest::Error) -> GeneratorError {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(&error);
    while let Some(cause) = source {
        message.push_str(&format!(": {cause}"));
        source = cause.source();
    }
    GeneratorError::Request(message)
}

impl Generator {
    pub fn new() -> Self {
        Self {
            model: env::var("MISTRAL_MODEL")
                .unwrap_or_else(|_| DEFAULT_MISTRAL_MODEL.to_string()),
            api_key: env::var("MISTRAL_API_KEY").ok(),
            backend: GeneratorBackend::Mistral,
            client: Client::new(),
        }
    }

    pub fn stub() -> Self {
        Self {
            model: "[stub]".to_string(),
            api_key: None,
            backend: GeneratorBackend::Stub,
            client: Client::new(),
        }
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn generate(&self, prompt: &str) -> Result<String, GeneratorError> {
        match self.backend {
            GeneratorBackend::Mistral => self.generate_mistral(prompt),
            GeneratorBackend::Stub => Ok(format!("Generation result for {prompt}")),
        }
    }

    fn generate_mistral(&self, prompt: &str) -> Result<String, GeneratorError> {
        let api_key = self.api_key.as_deref().ok_or(GeneratorError::MissingApiKey)?;
        println!(
            "generate_log: model={} prompt_chars={}",
            self.model,
            prompt.len()
        );
        let response = self
            .client
            .post(MISTRAL_CHAT_COMPLETIONS_URL)
            .bearer_auth(api_key)
            .json(&json!({
                "model": self.model,
                "messages": [{"role": "user", "content": prompt}]
            }))
            .send()
            .map_err(request_error)?;
        let status = response.status();
        let body = response
            .text()
            .map_err(request_error)?;

        if !status.is_success() {
            let message = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|payload| {
                    payload
                        .get("message")
                        .and_then(|message| message.as_str())
                        .map(str::to_owned)
                })
                .unwrap_or_else(|| "request failed".to_string());
            return Err(GeneratorError::Api {
                status: status.as_u16(),
                message,
            });
        }

        let payload: Value = serde_json::from_str(&body)
            .map_err(|error| GeneratorError::InvalidResponse(error.to_string()))?;
        payload
            .get("choices")
            .and_then(|choices| choices.get(0))
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(|content| content.as_str())
            .map(str::to_owned)
            .ok_or_else(|| {
                GeneratorError::InvalidResponse(
                    "missing choices[0].message.content".to_string(),
                )
            })
    }
}


#[cfg(test)]
mod test{
    use crate::tn::{Context, Message, Paragraph, ThoughtNode};
    use std::{collections::HashMap, sync::Arc};
    use crate::{brain::Brain, Generator};
    #[test]
    fn tn_invoke(){
        let mut tn = ThoughtNode::new("question", 9);
        tn.set_generator(Generator::stub());
        let msg = Message::Prompt("test".to_string());
        let p = Paragraph::from(&vec!(msg.clone(), msg));
        let prgfs = vec![Arc::new(p.clone()), Arc::new(p)];
        let ctx = Context {
            paragraphs: prgfs,
            inverse_token_map: HashMap::new(),
            embedding: vec![]
        };
        tn.set_context(&ctx);
        match tn.invoke().expect("stub invocation should succeed") {
            Message::AI(content) => assert_eq!(
                content,
                "Generation result for Prompt(\"test\")Prompt(\"test\")Prompt(\"test\")Prompt(\"test\")"
            ),
            other => panic!("unexpected message: {other:?}"),
        }
    }
    fn brain_build(){
        let b = Brain::build("2026/2/2", "Alex");
        let tn = ThoughtNode::new("question", 9);
        b.save(tn.clone());
        let tn_got = b.get(tn.id);
        assert_eq!(tn_got.id, tn.id);
    }
    #[test]
    fn brain_alloc(){
        let b = Brain::build("2026/2/2", "Alex");
        let ids = b.alloc(10);
        println!("{:?}", ids);
        assert_eq!(ids.len(), 10);
    }

    #[test]
    #[ignore = "requires MISTRAL_API_KEY and makes a billed Mistral API request"]
    fn mistral_smoke() {
        std::env::var("MISTRAL_API_KEY").expect("MISTRAL_API_KEY must be set");
        let generator = Generator::new();
        let answer = generator
            .generate("Reply with exactly: MAS LM OK")
            .expect("Mistral request should succeed");
        println!("model={}", generator.model());
        println!("Mistral response: {answer}");
        assert!(!answer.trim().is_empty());
    }
    // #[test]
    // fn test_brain_get_neighber() {
    //     let b = Brain::build("2026/2/2", "Alex");
    //     let mut tn = ThoughtNode::new("question", 9);
    //     let tn2 = ThoughtNode::new("question", 10);
    //     tn.links.push(Link {
    //         src: Arc::new(tn.clone()),
    //         des: Arc::new(tn2.clone()),
    //         time_stamp: TimeStamp {time: 0},
    //         // weight: f32,
    //         ltype: LinkType::Causal{reason: "".to_string()}
    //     });
    //     b.save(tn.clone());
    //     b.save(tn2.clone());
    //     let links = b.get_neighber(tn.id, 1);
    //     assert_eq!(links.len(), 1);
    //     assert_eq!(links[0].src.id, 9);
    // }
}
