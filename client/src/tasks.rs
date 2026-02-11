use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Pending,
    Active,
    Completed,
    Failed,
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "pending"),
            TaskStatus::Active => write!(f, "active"),
            TaskStatus::Completed => write!(f, "completed"),
            TaskStatus::Failed => write!(f, "failed"),
        }
    }
}

impl TaskStatus {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "pending" => Some(TaskStatus::Pending),
            "active" => Some(TaskStatus::Active),
            "completed" => Some(TaskStatus::Completed),
            "failed" => Some(TaskStatus::Failed),
            _ => None,
        }
    }

    pub fn indicator(&self) -> &'static str {
        match self {
            TaskStatus::Pending => "[ ]",
            TaskStatus::Active => "[>]",
            TaskStatus::Completed => "[x]",
            TaskStatus::Failed => "[!]",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub parent_id: Option<Uuid>,
    pub subtask_ids: Vec<Uuid>,
}

pub struct TaskManager {
    tasks: HashMap<Uuid, Task>,
    root_ids: Vec<Uuid>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            root_ids: Vec::new(),
        }
    }

    pub fn create_task(
        &mut self,
        title: String,
        description: String,
        parent_id: Option<Uuid>,
    ) -> Uuid {
        let id = Uuid::new_v4();
        self.create_task_with_id(id, title, description, parent_id);
        id
    }

    pub fn create_task_with_id(
        &mut self,
        id: Uuid,
        title: String,
        description: String,
        parent_id: Option<Uuid>,
    ) {
        let task = Task {
            id,
            title,
            description,
            status: TaskStatus::Pending,
            parent_id,
            subtask_ids: Vec::new(),
        };
        self.tasks.insert(id, task);

        if let Some(pid) = parent_id {
            if let Some(parent) = self.tasks.get_mut(&pid) {
                parent.subtask_ids.push(id);
            }
        } else {
            self.root_ids.push(id);
        }
    }

    pub fn update_status(&mut self, id: Uuid, status: TaskStatus) -> bool {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.status = status;
            true
        } else {
            false
        }
    }

    pub fn get(&self, id: &Uuid) -> Option<&Task> {
        self.tasks.get(id)
    }

    /// Returns a flat list of (depth, task) pairs for rendering the tree.
    pub fn tree_view(&self) -> Vec<(usize, &Task)> {
        let mut result = Vec::new();
        for &root_id in &self.root_ids {
            self.collect_tree(root_id, 0, &mut result);
        }
        result
    }

    fn collect_tree<'a>(&'a self, id: Uuid, depth: usize, out: &mut Vec<(usize, &'a Task)>) {
        if let Some(task) = self.tasks.get(&id) {
            out.push((depth, task));
            for &child_id in &task.subtask_ids {
                self.collect_tree(child_id, depth + 1, out);
            }
        }
    }

    /// Summary string for the AI system prompt.
    pub fn summary(&self) -> String {
        if self.tasks.is_empty() {
            return "No tasks.".to_string();
        }
        let mut lines = Vec::new();
        for (depth, task) in self.tree_view() {
            let indent = "  ".repeat(depth);
            lines.push(format!(
                "{}{} {} [{}] (id: {})",
                indent,
                task.status.indicator(),
                task.title,
                task.status,
                task.id
            ));
        }
        lines.join("\n")
    }
}
