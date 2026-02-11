use std::collections::HashSet;
use std::sync::Arc;

use anyhow::Result;
use crossterm::event::{Event, EventStream, KeyCode, KeyEventKind, KeyModifiers};
use futures::StreamExt;
use serde_json::Value;
use tokio::sync::Mutex;
use tokio::sync::mpsc;

use crate::ai::AiAgent;
use crate::event::AppEvent;
use crate::mcp::McpClient;
use crate::tasks::{TaskManager, TaskStatus};
use crate::timer::Scheduler;

#[derive(Debug, Clone)]
pub enum ChatRole {
    User,
    Ai,
    ToolCall,
    ToolResult,
    System,
    Error,
}

#[derive(Debug, Clone)]
pub struct ChatEntry {
    pub role: ChatRole,
    pub text: String,
}

pub struct App {
    pub chat_history: Vec<ChatEntry>,
    pub chat_scroll: usize,
    pub input_buffer: String,
    pub tasks: TaskManager,
    pub scheduler: Scheduler,
    pub ai_busy: bool,
    pub status_info: Option<String>,
    pub should_quit: bool,

    mcp: Arc<McpClient>,
    ai: Arc<Mutex<AiAgent>>,
    denied_tools: Arc<HashSet<String>>,
    event_tx: mpsc::UnboundedSender<AppEvent>,
    event_rx: mpsc::UnboundedReceiver<AppEvent>,
}

impl App {
    pub fn new(mcp: McpClient, ai: AiAgent, denied_tools: HashSet<String>) -> Self {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        Self {
            chat_history: vec![ChatEntry {
                role: ChatRole::System,
                text: "SpaceTraders AI Client ready. Type a message to begin.".into(),
            }],
            chat_scroll: 0,
            input_buffer: String::new(),
            tasks: TaskManager::new(),
            scheduler: Scheduler::new(),
            ai_busy: false,
            status_info: None,
            should_quit: false,
            mcp: Arc::new(mcp),
            ai: Arc::new(Mutex::new(ai)),
            denied_tools: Arc::new(denied_tools),
            event_tx,
            event_rx,
        }
    }

    pub async fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
        let mut reader = EventStream::new();

        loop {
            terminal.draw(|f| crate::ui::draw(f, self))?;

            // Determine next timer deadline
            let timer_sleep = match self.scheduler.next_deadline() {
                Some(deadline) => tokio::time::sleep_until(deadline),
                None => tokio::time::sleep(std::time::Duration::from_secs(3600)),
            };
            tokio::pin!(timer_sleep);

            tokio::select! {
                // Terminal input events (async via EventStream)
                Some(Ok(evt)) = reader.next() => {
                    self.handle_terminal_event(evt);
                }
                // App events from AI / tool results / timers
                Some(app_event) = self.event_rx.recv() => {
                    self.handle_app_event(app_event);
                }
                // Timer fired
                _ = &mut timer_sleep => {
                    let fired = self.scheduler.fire_due();
                    for timer in fired {
                        self.event_tx.send(AppEvent::TimerFired { context: timer.context }).ok();
                    }
                }
            }

            if self.should_quit {
                break;
            }
        }
        Ok(())
    }

    fn handle_terminal_event(&mut self, evt: Event) {
        if let Event::Key(key) = evt {
            // Only handle key press events (not release/repeat)
            if key.kind != KeyEventKind::Press {
                return;
            }
            match (key.code, key.modifiers) {
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                    self.should_quit = true;
                }
                (KeyCode::Esc, _) => {
                    self.should_quit = true;
                }
                (KeyCode::Enter, _) => {
                    if !self.input_buffer.is_empty() {
                        let msg = self.input_buffer.drain(..).collect::<String>();
                        self.event_tx.send(AppEvent::UserInput(msg)).ok();
                    }
                }
                (KeyCode::Char(c), _) => {
                    self.input_buffer.push(c);
                }
                (KeyCode::Backspace, _) => {
                    self.input_buffer.pop();
                }
                (KeyCode::PageUp, _) => {
                    self.chat_scroll = self.chat_scroll.saturating_add(5);
                }
                (KeyCode::PageDown, _) => {
                    self.chat_scroll = self.chat_scroll.saturating_sub(5);
                }
                _ => {}
            }
        }
    }

    fn handle_app_event(&mut self, evt: AppEvent) {
        match evt {
            AppEvent::UserInput(msg) => {
                self.chat_history.push(ChatEntry {
                    role: ChatRole::User,
                    text: msg.clone(),
                });
                self.chat_scroll = 0;
                self.start_ai_turn(msg);
            }
            AppEvent::AiText(text) => {
                self.chat_history.push(ChatEntry {
                    role: ChatRole::Ai,
                    text,
                });
                self.chat_scroll = 0;
            }
            AppEvent::AiToolCall { id: _, name, args } => {
                let args_short = truncate_string(&args.to_string(), 200);
                self.chat_history.push(ChatEntry {
                    role: ChatRole::ToolCall,
                    text: format!("{name}({args_short})"),
                });
                self.chat_scroll = 0;
            }
            AppEvent::ToolResult { id: _, result } => {
                let result_short = truncate_string(&result, 300);
                self.chat_history.push(ChatEntry {
                    role: ChatRole::ToolResult,
                    text: result_short,
                });
                self.chat_scroll = 0;
            }
            AppEvent::AiFinished => {
                self.ai_busy = false;
            }
            AppEvent::TimerFired { context } => {
                self.chat_history.push(ChatEntry {
                    role: ChatRole::System,
                    text: format!("Timer: {context}"),
                });
                self.chat_scroll = 0;
                let wake_msg = format!("[Timer fired] {context}");
                self.start_ai_turn(wake_msg);
            }
            AppEvent::TaskCreate {
                id,
                title,
                description,
                parent_id,
            } => {
                self.tasks
                    .create_task_with_id(id, title, description, parent_id);
            }
            AppEvent::TaskUpdate { id, status } => {
                self.tasks.update_status(id, status);
            }
            AppEvent::Error(err) => {
                self.chat_history.push(ChatEntry {
                    role: ChatRole::Error,
                    text: err,
                });
                self.chat_scroll = 0;
                self.ai_busy = false;
            }
        }
    }

    fn start_ai_turn(&mut self, user_message: String) {
        if self.ai_busy {
            self.chat_history.push(ChatEntry {
                role: ChatRole::System,
                text: "AI is busy, please wait...".into(),
            });
            return;
        }
        self.ai_busy = true;

        let ai = self.ai.clone();
        let mcp = self.mcp.clone();
        let tx = self.event_tx.clone();
        let task_summary = self.tasks.summary();
        let denied = self.denied_tools.clone();

        tokio::spawn(async move {
            if let Err(e) =
                run_ai_turn(ai, mcp, tx.clone(), user_message, task_summary, denied).await
            {
                tx.send(AppEvent::Error(format!("AI error: {e}"))).ok();
            }
            tx.send(AppEvent::AiFinished).ok();
        });
    }
}

/// Pseudo-tool definitions that are handled locally (not on MCP).
pub fn pseudo_tools() -> Vec<Value> {
    vec![
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "create_task",
                "description": "Create a new task or subtask. Use this to track multi-step goals.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "title": { "type": "string", "description": "Short title for the task" },
                        "description": { "type": "string", "description": "Detailed description" },
                        "parent_id": { "type": "string", "description": "UUID of parent task (omit for top-level task)" }
                    },
                    "required": ["title", "description"]
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "update_task",
                "description": "Update the status of a task.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "id": { "type": "string", "description": "UUID of the task" },
                        "status": { "type": "string", "enum": ["pending", "active", "completed", "failed"], "description": "New status" }
                    },
                    "required": ["id", "status"]
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "set_timer",
                "description": "Set a timer to wake up after a delay. Use this when waiting for travel, cooldowns, etc.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "seconds": { "type": "integer", "description": "Seconds to wait" },
                        "context": { "type": "string", "description": "What to do when the timer fires (this message will be sent back to you)" },
                        "task_id": { "type": "string", "description": "Optional UUID of associated task" }
                    },
                    "required": ["seconds", "context"]
                }
            }
        }),
    ]
}

const PSEUDO_TOOL_NAMES: &[&str] = &["create_task", "update_task", "set_timer"];

/// Run a full AI turn: send message, execute tool calls, loop until done.
async fn run_ai_turn(
    ai: Arc<Mutex<AiAgent>>,
    mcp: Arc<McpClient>,
    tx: mpsc::UnboundedSender<AppEvent>,
    user_message: String,
    task_summary: String,
    denied_tools: Arc<HashSet<String>>,
) -> Result<()> {
    {
        let mut agent = ai.lock().await;
        let base_prompt = build_system_prompt(&task_summary);
        agent.update_system_prompt(base_prompt);
        agent.push_user_message(&user_message);
    }

    loop {
        let (text, tool_calls, _finish_reason) = {
            let agent = ai.lock().await;
            agent.send().await?
        };

        if let Some(ref t) = text {
            if !t.is_empty() {
                tx.send(AppEvent::AiText(t.clone())).ok();
            }
        }

        if tool_calls.is_empty() {
            let mut agent = ai.lock().await;
            agent.push_assistant_message(text, None);
            break;
        }

        {
            let mut agent = ai.lock().await;
            agent.push_assistant_message(text, Some(tool_calls.clone()));
        }

        for tc in &tool_calls {
            let name = &tc.function.name;
            let args: Value = serde_json::from_str(&tc.function.arguments)
                .unwrap_or(Value::Object(Default::default()));

            tx.send(AppEvent::AiToolCall {
                id: tc.id.clone(),
                name: name.clone(),
                args: args.clone(),
            })
            .ok();

            let result = if PSEUDO_TOOL_NAMES.contains(&name.as_str()) {
                handle_pseudo_tool(name, &args, &tx)
            } else if denied_tools.contains(name) {
                format!("Error: tool '{name}' is blocked by settings")
            } else {
                match mcp.call_tool(name, Some(args)).await {
                    Ok(r) => r,
                    Err(e) => format!("Error: {e}"),
                }
            };

            tx.send(AppEvent::ToolResult {
                id: tc.id.clone(),
                result: result.clone(),
            })
            .ok();

            {
                let mut agent = ai.lock().await;
                agent.push_tool_result(&tc.id, &result);
            }
        }
    }

    Ok(())
}

fn handle_pseudo_tool(name: &str, args: &Value, tx: &mpsc::UnboundedSender<AppEvent>) -> String {
    match name {
        "create_task" => {
            let title = args["title"].as_str().unwrap_or("Untitled").to_string();
            let description = args["description"].as_str().unwrap_or("").to_string();
            let parent_id = args["parent_id"]
                .as_str()
                .and_then(|s| uuid::Uuid::parse_str(s).ok());
            let id = uuid::Uuid::new_v4();
            tx.send(AppEvent::TaskCreate {
                id,
                title: title.clone(),
                description,
                parent_id,
            })
            .ok();
            format!("Task created with id: {id}, title: {title}")
        }
        "update_task" => {
            let id = args["id"]
                .as_str()
                .and_then(|s| uuid::Uuid::parse_str(s).ok());
            let status = args["status"].as_str().and_then(TaskStatus::from_str);

            match (id, status) {
                (Some(id), Some(status)) => {
                    tx.send(AppEvent::TaskUpdate { id, status }).ok();
                    format!("Task {id} updated to {status}")
                }
                _ => "Error: invalid id or status".to_string(),
            }
        }
        "set_timer" => {
            let seconds = args["seconds"].as_u64().unwrap_or(60);
            let context = args["context"]
                .as_str()
                .unwrap_or("timer fired")
                .to_string();
            let tx2 = tx.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
                tx2.send(AppEvent::TimerFired { context }).ok();
            });
            format!("Timer set for {seconds} seconds")
        }
        _ => "Unknown pseudo-tool".to_string(),
    }
}

fn build_system_prompt(task_summary: &str) -> String {
    format!(
        r#"You are an AI agent playing SpaceTraders, a space trading and exploration game.
You control ships, mine resources, trade goods, and complete contracts.

You have access to SpaceTraders game tools (MCP tools) and local management tools:
- create_task: Create tasks/subtasks to track your goals
- update_task: Update task status (pending/active/completed/failed)
- set_timer: Set a wake-up timer for when you need to wait (travel, cooldowns)

When given a goal:
1. Break it into tasks and subtasks using create_task
2. Work through them step by step, updating status as you go
3. When an action requires waiting (e.g., navigation takes time), use set_timer
4. When the timer fires, you'll receive a message — continue where you left off

Always use the 'symbol' parameter in game tools to identify which agent you're acting as.

Current tasks:
{task_summary}

Be concise in your responses. Focus on taking actions."#
    )
}

fn truncate_string(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max])
    }
}
