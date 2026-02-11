use anyhow::Result;
use rmcp::model::{CallToolRequestParam, Tool};
use rmcp::service::RunningService;
use rmcp::transport::TokioChildProcess;
use rmcp::{RoleClient, ServiceExt};
use serde_json::Value;
use std::path::PathBuf;
use tokio::process::Command;

pub struct McpClient {
    service: RunningService<RoleClient, ()>,
}

impl McpClient {
    pub async fn connect(mcp_manifest_path: PathBuf) -> Result<Self> {
        let mut cmd = Command::new("cargo");
        cmd.arg("run")
            .arg("--manifest-path")
            .arg(mcp_manifest_path.to_str().unwrap());

        let transport = TokioChildProcess::new(cmd)?;
        let service = ().serve(transport).await?;

        if let Some(info) = service.peer_info() {
            tracing::info!("Connected to MCP server: {:?}", info.server_info);
        }

        Ok(Self { service })
    }

    pub async fn list_tools(&self) -> Result<Vec<Tool>> {
        let tools = self.service.list_all_tools().await?;
        Ok(tools)
    }

    pub async fn call_tool(&self, name: &str, args: Option<Value>) -> Result<String> {
        let arguments = args.and_then(|v| v.as_object().cloned());
        let name_owned: String = name.to_string();

        let result = self
            .service
            .call_tool(CallToolRequestParam {
                name: name_owned.into(),
                arguments,
            })
            .await?;

        if result.is_error.unwrap_or(false) {
            let text = result
                .content
                .iter()
                .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
                .collect::<Vec<_>>()
                .join("\n");
            anyhow::bail!("Tool error: {text}");
        }

        let text = result
            .content
            .iter()
            .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
            .collect::<Vec<_>>()
            .join("\n");

        Ok(text)
    }

    /// Convert MCP tools to OpenAI function-calling format
    pub fn tools_to_openai_format(tools: &[Tool]) -> Vec<Value> {
        tools
            .iter()
            .map(|t| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description.as_deref().unwrap_or(""),
                        "parameters": t.input_schema,
                    }
                })
            })
            .collect()
    }

    pub async fn shutdown(self) -> Result<()> {
        self.service.cancel().await?;
        Ok(())
    }
}
