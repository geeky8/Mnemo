use crate::memory::{Bm25MemoryIndex, MemoryIndex, MemoryStore, SqliteMemoryStore};
use crate::tools::{AddMemoryTool, QueryMemoryTool};
use anyhow::Result;
use serde_json::{json, Value};
use std::sync::Arc;

/// MCP Server for AI Memory
pub struct MemoryMcpServer {
    #[allow(dead_code)]
    store: Arc<dyn MemoryStore>,
    #[allow(dead_code)]
    index: Arc<dyn MemoryIndex>,
    add_tool: AddMemoryTool,
    query_tool: QueryMemoryTool,
}

impl MemoryMcpServer {
    /// Create a new memory MCP server
    pub async fn new(db_path: &str) -> Result<Self> {
        // Initialize storage and index
        let store = Arc::new(SqliteMemoryStore::new(db_path)?);
        let index = Arc::new(Bm25MemoryIndex::new());

        // Re-index existing memories from store
        // (for now, in v0, this is a no-op since we start fresh)

        let add_tool = AddMemoryTool::new(store.clone(), index.clone());
        let query_tool = QueryMemoryTool::new(store.clone(), index.clone());

        Ok(Self {
            store,
            index,
            add_tool,
            query_tool,
        })
    }

    /// Create an in-memory server (for testing)
    #[allow(dead_code)]
    pub async fn in_memory() -> Result<Self> {
        let store = Arc::new(SqliteMemoryStore::in_memory()?);
        let index = Arc::new(Bm25MemoryIndex::new());

        let add_tool = AddMemoryTool::new(store.clone(), index.clone());
        let query_tool = QueryMemoryTool::new(store.clone(), index.clone());

        Ok(Self {
            store,
            index,
            add_tool,
            query_tool,
        })
    }

    /// Handle a tool call
    pub async fn handle_tool_call(&self, tool_name: &str, params: Value) -> Result<Value> {
        match tool_name {
            "memory_add" => self.add_tool.execute(params).await,
            "memory_query" => self.query_tool.execute(params).await,
            _ => Err(anyhow::anyhow!("Unknown tool: {}", tool_name)),
        }
    }

    /// Get list of available tools
    pub fn get_tools(&self) -> Vec<Value> {
        vec![
            AddMemoryTool::definition(),
            QueryMemoryTool::definition(),
        ]
    }
}

/// Parse an MCP JSON-RPC request and route it
pub async fn handle_request(server: &MemoryMcpServer, request: Value) -> Value {
    let method = request
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");

    let id = request.get("id").cloned();

    match method {
        "tools/list" => {
            let result = json!({
                "tools": server.get_tools()
            });
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": result
            })
        }
        "tools/call" => {
            let params = request.get("params").cloned().unwrap_or(Value::Object(Default::default()));
            
            // Extract tool name from params
            let tool_name = params
                .get("name")
                .and_then(|n| n.as_str())
                .map(|s| s.to_string());
            
            // Arguments can be either in "arguments" key or directly in params
            let args = if let Some(args_val) = params.get("arguments") {
                args_val.clone()
            } else {
                // Fallback: use all keys except 'name'
                if let Value::Object(obj) = &params {
                    let mut filtered = obj.clone();
                    filtered.remove("name");
                    if !filtered.is_empty() {
                        Value::Object(filtered)
                    } else {
                        Value::Object(Default::default())
                    }
                } else {
                    Value::Object(Default::default())
                }
            };

            match tool_name {
                Some(name) => match server.handle_tool_call(&name, args).await {
                    Ok(result) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": result
                    }),
                    Err(e) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": {
                            "code": -1,
                            "message": e.to_string()
                        }
                    }),
                },
                None => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": {
                        "code": -32600,
                        "message": "Invalid Request: missing 'name'"
                    }
                }),
            }
        }
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32601,
                "message": "Method not found"
            }
        }),
    }
}
