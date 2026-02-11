mod ai;
mod app;
mod event;
mod mcp;
mod settings;
mod tasks;
mod timer;
mod ui;

use std::path::PathBuf;

use anyhow::Result;

use crate::ai::AiAgent;
use crate::app::App;
use crate::mcp::McpClient;
use crate::settings::Settings;

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env from project root
    dotenvy::from_path("../.env").ok();
    dotenvy::dotenv().ok();

    // Load settings
    let settings_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("settings.json");
    let settings = Settings::load(&settings_path)?;

    let ai_api_key = std::env::var("AI_API_KEY").expect("AI_API_KEY must be set in .env");
    let ai_base_url =
        std::env::var("AI_BASE_URL").unwrap_or_else(|_| "https://api.openai.com/v1".into());
    let ai_model = std::env::var("AI_MODEL").unwrap_or_else(|_| "gpt-4o".into());

    // Connect to MCP server
    let mcp_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../mcp/Cargo.toml");
    let mcp = McpClient::connect(mcp_manifest).await?;

    // Discover tools from MCP server, then filter by settings
    let mcp_tools = mcp.list_tools().await?;
    let all_mcp_count = mcp_tools.len();
    let filtered_tools: Vec<_> = mcp_tools
        .into_iter()
        .filter(|t| settings.is_tool_allowed(&t.name))
        .collect();
    let mut openai_tools = McpClient::tools_to_openai_format(&filtered_tools);
    openai_tools.extend(app::pseudo_tools());

    eprintln!(
        "Discovered {} MCP tools, {} allowed after filtering, {} total with local tools",
        all_mcp_count,
        filtered_tools.len(),
        openai_tools.len()
    );

    // Create AI agent
    let ai = AiAgent::new(
        ai_api_key,
        ai_base_url,
        ai_model,
        String::new(), // system prompt is set dynamically per turn
        openai_tools,
    );

    // Also pass denied tool names to App so MCP calls are blocked at runtime too
    let denied_tools = settings.denied_tool_names();

    // Set up terminal
    let mut terminal = ratatui::init();
    crossterm::terminal::enable_raw_mode()?;

    // Run the app
    let mut app = App::new(mcp, ai, denied_tools);
    let result = app.run(&mut terminal).await;

    // Restore terminal
    ratatui::restore();

    result
}
