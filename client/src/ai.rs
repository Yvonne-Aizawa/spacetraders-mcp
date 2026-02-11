use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: Option<String>,
    tool_calls: Option<Vec<ToolCall>>,
}

pub struct AiAgent {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
    system_prompt: String,
    pub history: Vec<ChatMessage>,
    tools: Vec<Value>,
}

impl AiAgent {
    pub fn new(
        api_key: String,
        base_url: String,
        model: String,
        system_prompt: String,
        tools: Vec<Value>,
    ) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url,
            model,
            system_prompt,
            history: Vec::new(),
            tools,
        }
    }

    pub fn update_tools(&mut self, tools: Vec<Value>) {
        self.tools = tools;
    }

    pub fn update_system_prompt(&mut self, prompt: String) {
        self.system_prompt = prompt;
    }

    pub fn push_user_message(&mut self, content: &str) {
        self.history.push(ChatMessage {
            role: "user".into(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
        });
    }

    pub fn push_assistant_message(
        &mut self,
        content: Option<String>,
        tool_calls: Option<Vec<ToolCall>>,
    ) {
        self.history.push(ChatMessage {
            role: "assistant".into(),
            content,
            tool_calls,
            tool_call_id: None,
        });
    }

    pub fn push_tool_result(&mut self, tool_call_id: &str, result: &str) {
        self.history.push(ChatMessage {
            role: "tool".into(),
            content: Some(result.into()),
            tool_calls: None,
            tool_call_id: Some(tool_call_id.into()),
        });
    }

    /// Send the current conversation to the LLM and return the response.
    /// Returns (text_content, tool_calls, finish_reason).
    pub async fn send(&self) -> Result<(Option<String>, Vec<ToolCall>, String)> {
        let mut messages = vec![ChatMessage {
            role: "system".into(),
            content: Some(self.system_prompt.clone()),
            tool_calls: None,
            tool_call_id: None,
        }];
        messages.extend(self.history.clone());

        let mut body = serde_json::json!({
            "model": self.model,
            "messages": messages,
        });

        if !self.tools.is_empty() {
            body["tools"] = Value::Array(self.tools.clone());
            body["tool_choice"] = Value::String("auto".into());
        }

        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("API error {status}: {text}");
        }

        let completion: ChatCompletionResponse = resp.json().await?;
        let choice = completion
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("No choices in response"))?;

        let text = choice.message.content;
        let tool_calls = choice.message.tool_calls.unwrap_or_default();
        let finish_reason = choice.finish_reason.unwrap_or_else(|| "stop".into());

        Ok((text, tool_calls, finish_reason))
    }
}
