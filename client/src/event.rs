use serde_json::Value;
use uuid::Uuid;

use crate::tasks::TaskStatus;

#[derive(Debug, Clone)]
pub enum AppEvent {
    UserInput(String),
    AiText(String),
    AiToolCall {
        id: String,
        name: String,
        args: Value,
    },
    ToolResult {
        id: String,
        result: String,
    },
    AiFinished,
    TimerFired {
        context: String,
    },
    TaskCreate {
        id: Uuid,
        title: String,
        description: String,
        parent_id: Option<Uuid>,
    },
    TaskUpdate {
        id: Uuid,
        status: TaskStatus,
    },
    Error(String),
}
