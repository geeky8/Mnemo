use crate::memory::{MemoryIndex, MemoryStore};
use anyhow::Result;
use serde_json::{json, Value};

/// Tool for querying memories via semantic search
pub struct QueryMemoryTool {
    _store: std::sync::Arc<dyn MemoryStore>,
    index: std::sync::Arc<dyn MemoryIndex>,
}

impl QueryMemoryTool {
    pub fn new(store: std::sync::Arc<dyn MemoryStore>, index: std::sync::Arc<dyn MemoryIndex>) -> Self {
        Self {
            _store: store,
            index,
        }
    }

    /// Execute the memory_query tool
    pub async fn execute(&self, params: Value) -> Result<Value> {
        // Parse input
        let query = params
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'query' parameter"))?;

        let user_id = params
            .get("user_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'user_id' parameter"))?;

        let project_id = params
            .get("project_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'project_id' parameter"))?;

        let limit = params
            .get("limit")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        // Query the index
        let results = self.index.query(query, user_id, project_id, limit).await?;

        // Format results
        let memories: Vec<Value> = results
            .iter()
            .map(|result| {
                json!({
                    "id": result.memory.id,
                    "text": result.memory.text,
                    "kind": result.memory.kind.as_str(),
                    "importance": result.memory.importance,
                    "relevance_score": result.score,
                })
            })
            .collect();

        Ok(json!({
            "success": true,
            "count": memories.len(),
            "memories": memories
        }))
    }

    /// Get the tool definition for MCP
    pub fn definition() -> Value {
        json!({
            "name": "memory_query",
            "description": "Query memories using semantic search, sorted by relevance and importance",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query text"
                    },
                    "user_id": {
                        "type": "string",
                        "description": "User identifier"
                    },
                    "project_id": {
                        "type": "string",
                        "description": "Project identifier"
                    },
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 100,
                        "description": "Maximum number of results",
                        "default": 10
                    }
                },
                "required": ["query", "user_id", "project_id"]
            }
        })
    }
}
