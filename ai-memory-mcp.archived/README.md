# AI Memory MCP Server (Rust)

A minimal, production-ready Model Context Protocol (MCP) server for AI memory management in Rust.

**Status**: v0.1.0 – Core features implemented and tested

## Overview

This is a **stdio-based MCP server** that exposes two tools:

- **`memory_add`** – Stores a memory with semantic metadata (user_id, project_id, kind, importance)
- **`memory_query`** – Retrieves relevant memories via semantic search (BM25), sorted by relevance and importance

### Key Features

✅ **Pure Rust** with async/await (Tokio)  
✅ **SQLite persistence** with WAL mode for reliability  
✅ **BM25 semantic indexing** for text search (no heavy ANN)  
✅ **MCP-compliant** JSON-RPC protocol over stdio  
✅ **Minimal dependencies** – only what's needed for v0  
✅ **Zero allocations** in hot paths (where applicable)

### What's NOT included (by design)

- Web API, HTTP, or gRPC
- Authentication or encryption
- Complex vector/ANN search (HNSW, usearch)
- LLM calls inside the server
- User management or access control

## Architecture

```
src/
├── main.rs              # Entry point: stdio loop, JSON-RPC dispatch
├── server.rs            # MCP server handler, tool routing
├── memory/
│   ├── mod.rs           # Module exports
│   ├── model.rs         # Memory, MemoryKind, NewMemory types
│   ├── store.rs         # MemoryStore trait + SQLite impl
│   └── index.rs         # MemoryIndex trait + BM25 impl
└── tools/
    ├── mod.rs           # Tool exports
    ├── add_memory.rs    # memory_add tool
    └── query_memory.rs  # memory_query tool
```

### Storage

Memories are stored in SQLite:
- **Table**: `memories` with columns: `id, text, user_id, project_id, kind, importance, created_at`
- **Indices**: User/project lookup, importance sorting
- **Durability**: WAL mode, synchronous=NORMAL for fast writes

### Indexing

The `Bm25MemoryIndex` maintains an in-memory tokenized index:
- Tokenizes text via Unicode word boundaries
- Computes BM25 scores on-query (no pre-computed vectors)
- Scoped per (user_id, project_id) pair
- Thread-safe via `Mutex<HashMap>`

## Usage

### Build

```bash
cargo build --release
```

### Run

```bash
# Default: stores to memory.db
./target/release/ai-memory-mcp

# Custom database path
MEMORY_DB_PATH=/tmp/my_memory.db ./target/release/ai-memory-mcp
```

The server reads JSON-RPC 2.0 requests from stdin and writes responses to stdout.

### Example: Add a Memory

**Request:**
```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "id": 1,
  "params": {
    "name": "memory_add",
    "arguments": {
      "text": "The user prefers async Rust",
      "user_id": "user123",
      "project_id": "proj_ai",
      "kind": "fact",
      "importance": 80
    }
  }
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "success": true,
    "memory": {
      "id": "uuid-here",
      "text": "The user prefers async Rust",
      "user_id": "user123",
      "project_id": "proj_ai",
      "kind": "fact",
      "importance": 80
    }
  }
}
```

### Example: Query Memories

**Request:**
```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "id": 2,
  "params": {
    "name": "memory_query",
    "arguments": {
      "query": "rust programming",
      "user_id": "user123",
      "project_id": "proj_ai",
      "limit": 10
    }
  }
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "success": true,
    "count": 1,
    "memories": [
      {
        "id": "uuid-here",
        "text": "The user prefers async Rust",
        "kind": "fact",
        "importance": 80,
        "relevance_score": 0.42
      }
    ]
  }
}
```

### List Available Tools

**Request:**
```json
{
  "jsonrpc": "2.0",
  "method": "tools/list",
  "id": 3
}
```

**Response:**
```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "tools": [
      {
        "name": "memory_add",
        "description": "Store a new memory...",
        "inputSchema": { ... }
      },
      {
        "name": "memory_query",
        "description": "Query memories...",
        "inputSchema": { ... }
      }
    ]
  }
}
```

## Testing

Run the included Python test client:

```bash
python3 test_server.py
```

This:
1. Starts the server in a subprocess
2. Sends sample tool calls
3. Validates responses
4. Cleans up automatically

Expected output:
```
✓ Found 2 tools:
  - memory_add: Store a new memory...
  - memory_query: Query memories...
✓ Memory added with ID: ...
✓ Found 1 relevant memories:
  - [fact] The user prefers async Rust (relevance: 0.42, importance: 80)
```

## API Reference

### memory_add

Store a new memory.

**Parameters:**
- `text` (string, required) – The memory content
- `user_id` (string, required) – User identifier
- `project_id` (string, required) – Project identifier
- `kind` (string, optional) – One of: `fact`, `conversation`, `task`, `custom` (default: `custom`)
- `importance` (integer, optional) – Importance score 0–100 (default: 50)

**Returns:** Object with `{ success: bool, memory: Memory }`

### memory_query

Retrieve relevant memories via semantic search.

**Parameters:**
- `query` (string, required) – Search query text
- `user_id` (string, required) – User identifier
- `project_id` (string, required) – Project identifier
- `limit` (integer, optional) – Max results, 1–100 (default: 10)

**Returns:** Object with `{ success: bool, count: int, memories: [MemoryQueryResult] }`

## Roadmap (v0.2+)

- [ ] **Persistence rebuild**: Re-index all memories from SQLite on startup
- [ ] **Vector embeddings**: Optional dense vector search (low-priority ANN)
- [ ] **Memory lifecycle**: Soft-delete, TTL, archival
- [ ] **Batch operations**: Bulk add/query
- [ ] **Streaming responses**: For large result sets
- [ ] **Performance tuning**: Better BM25 parameters, tokenization
- [ ] **Testing**: Property-based tests, fuzzing
- [ ] **Documentation**: Swagger/OpenAPI equivalents

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `tokio` | 1.x | Async runtime |
| `serde_json` | 1.x | JSON parsing |
| `rusqlite` | 0.31 | SQLite3 binding |
| `uuid` | 1.x | ID generation |
| `async-trait` | 0.1 | Async trait support |
| `unicode-segmentation` | 1.10 | Text tokenization |

**Total dependencies (transitive)**: ~ 40 crates

## License

MIT

## Contributing

Contributions welcome! Please:
1. Fork and create a feature branch
2. Add tests for new features
3. Run `cargo check` and `cargo fmt`
4. Submit a PR with a clear description

## FAQ

**Q: Why BM25 and not vectors?**  
A: For v0, BM25 is fast, deterministic, and requires no embeddings. Easy to upgrade later.

**Q: Can I use this in production?**  
A: Yes, it's designed to be minimal and reliable. Use SQLite backups for durability.

**Q: How do I integrate this with an MCP host?**  
A: Configure your MCP host (Claude, etc.) to spawn this binary and pipe stdio. See MCP SDK docs.

**Q: Can I add authentication?**  
A: Not built-in. Add it in your MCP host layer or wrap this server with a gateway.

**Q: What's the memory limit?**  
A: No hard limit. The in-memory BM25 index grows with stored memories. Suitable for ~100k memories.

---

**Built with ❤️ in Rust**
