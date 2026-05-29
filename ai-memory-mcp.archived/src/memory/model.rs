use serde::{Deserialize, Serialize};
use std::time::SystemTime;
use uuid::Uuid;

/// Kind of memory (for categorization)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemoryKind {
    /// Factual memory
    Fact,
    /// Conversational memory
    Conversation,
    /// Task or action memory
    Task,
    /// Custom/miscellaneous
    Custom,
}

impl MemoryKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            MemoryKind::Fact => "fact",
            MemoryKind::Conversation => "conversation",
            MemoryKind::Task => "task",
            MemoryKind::Custom => "custom",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "fact" => Some(MemoryKind::Fact),
            "conversation" => Some(MemoryKind::Conversation),
            "task" => Some(MemoryKind::Task),
            "custom" => Some(MemoryKind::Custom),
            _ => None,
        }
    }
}

/// A stored memory record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub text: String,
    pub user_id: String,
    pub project_id: String,
    pub kind: MemoryKind,
    /// Importance score (0-100, higher = more important)
    pub importance: u32,
    pub created_at: SystemTime,
}

/// A new memory to be inserted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewMemory {
    pub text: String,
    pub user_id: String,
    pub project_id: String,
    pub kind: MemoryKind,
    pub importance: u32,
}

impl NewMemory {
    pub fn new(
        text: String,
        user_id: String,
        project_id: String,
        kind: MemoryKind,
        importance: u32,
    ) -> Self {
        Self {
            text,
            user_id,
            project_id,
            kind,
            importance,
        }
    }

    pub fn into_memory(self) -> Memory {
        Memory {
            id: Uuid::new_v4().to_string(),
            text: self.text,
            user_id: self.user_id,
            project_id: self.project_id,
            kind: self.kind,
            importance: self.importance,
            created_at: SystemTime::now(),
        }
    }
}

/// Query result with relevance score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryQueryResult {
    pub memory: Memory,
    /// Relevance score from semantic search (0-1)
    pub score: f64,
}
