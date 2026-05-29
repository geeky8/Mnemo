mod memory;
mod server;
mod tools;

use anyhow::Result;
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_level(true)
        .init();

    // Initialize the server
    let db_path = std::env::var("MEMORY_DB_PATH")
        .unwrap_or_else(|_| "memory.db".to_string());

    let mcp_server = server::MemoryMcpServer::new(&db_path).await?;

    // Set up stdio handling
    let stdin = std::io::stdin();
    let reader = BufReader::new(stdin.lock());
    let mut writer = std::io::stdout();

    // Main event loop: read JSON-RPC requests from stdin
    for line in reader.lines() {
        match line {
            Ok(line) => {
                if line.trim().is_empty() {
                    continue;
                }

                match serde_json::from_str::<Value>(&line) {
                    Ok(request) => {
                        let response = server::handle_request(&mcp_server, request).await;
                        let response_str = serde_json::to_string(&response)?;
                        writeln!(writer, "{}", response_str)?;
                        writer.flush()?;
                    }
                    Err(e) => {
                        let error_response = serde_json::json!({
                            "jsonrpc": "2.0",
                            "error": {
                                "code": -32700,
                                "message": "Parse error"
                            }
                        });
                        let response_str = serde_json::to_string(&error_response)?;
                        writeln!(writer, "{}", response_str)?;
                        writer.flush()?;
                        tracing::error!("Failed to parse request: {}", e);
                    }
                }
            }
            Err(e) => {
                tracing::error!("Failed to read line: {}", e);
                break;
            }
        }
    }

    Ok(())
}
