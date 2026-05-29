use crate::memory::{MemoryIndex, MemoryKind, MemoryStore, NewMemory};
use anyhow::Result;
use serde_json::{json, Value};

/// Tool for adding memories to the system
pub struct AddMemoryTool {
    store: std::sync::Arc<dyn MemoryStore>,
    index: std::sync::Arc<dyn MemoryIndex>,
}

impl AddMemoryTool {
    pub fn new(store: std::sync::Arc<dyn MemoryStore>, index: std::sync::Arc<dyn MemoryIndex>) -> Self {
        Self { store, index }
    }

    /// Execute the add_memory tool
    pub async fn execute(&self, params: Value) -> Result<Value> {
        // Parse input
        let text = params
            .get("text")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'text' parameter"))?
            .to_string();

        let user_id = params
            .get("user_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'user_id' parameter"))?
            .to_string();

        let project_id = params
            .get("project_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'project_id' parameter"))?
            .to_string();

        let kind_str = params
            .get("kind")
            .and_then(|v| v.as_str())
            .unwrap_or("custom");

        let kind = MemoryKind::from_str(kind_str)
            .ok_or_else(|| anyhow::anyhow!("Invalid memory kind: {}", kind_str))?;

        let importance = params
            .get("importance")
            .and_then(|v| v.as_u64())
            .unwrap_or(50) as u32;

        if importance > 100 {
            return Err(anyhow::anyhow!("Importance must be 0-100"));
        }

        // Create and store memory
        let new_memory = NewMemory::new(text, user_id, project_id, kind, importance);
        let memory = self.store.add_memory(new_memory).await?;

        // Index it
        self.index.index_memory(&memory).await?;

        Ok(json!({
            "success": true,
            "memory": {
                "id": memory.id,
                "text": memory.text,
                "user_id": memory.user_id,
                "project_id": memory.project_id,
                "kind": memory.kind.as_str(),
                "importance": memory.importance,
            }
        }))
    }

    /// Get the tool definition for MCP
    pub fn definition() -> Value {
        json!({
            "name": "memory_add",
            "description": "Store a new memory with text, user context, and importance level",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": {
                        "type": "string",
                        "description": "The memory content to store"
                    },
                    "user_id": {
                        "type": "string",
                        "description": "User identifier"
                    },
                    "project_id": {
                        "type": "string",
                        "description": "Project identifier"
                    },
                    "kind": {
                        "type": "string",
                        "enum": ["fact", "conversation", "task", "custom"],
                        "description": "Type of memory",
                        "default": "custom"
                    },
                    "importance": {
                        "type": "integer",
                        "minimum": 0,
                        "maximum": 100,
                        "description": "Importance score (0-100)",
                        "default": 50
                    }
                },
                "required": ["text", "user_id", "project_id"]
            }
        })
    }
}
