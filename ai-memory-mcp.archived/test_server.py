#!/usr/bin/env python3
"""
Simple MCP client to test the memory server via stdio.
"""

import json
import subprocess
import sys
import tempfile
import os
from pathlib import Path


def run_server_test():
    """Test the memory server with sample requests."""
    
    # Create a temporary database file
    with tempfile.TemporaryDirectory() as tmpdir:
        db_path = os.path.join(tmpdir, "test.db")
        
        # Start the server as a subprocess
        env = os.environ.copy()
        env["MEMORY_DB_PATH"] = db_path
        env["RUST_LOG"] = "debug"
        
        process = subprocess.Popen(
            ["./target/debug/ai-memory-mcp"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            env=env,
            bufsize=1,
        )
        
        def send_request(method, params=None, id_num=1):
            """Send a JSON-RPC request to the server."""
            request = {
                "jsonrpc": "2.0",
                "method": method,
                "id": id_num,
            }
            if params:
                request["params"] = params
            
            json_str = json.dumps(request)
            print(f"\n>>> Sending: {json_str}")
            process.stdin.write(json_str + "\n")
            process.stdin.flush()
            
            # Read response
            response_line = process.stdout.readline()
            if response_line:
                print(f"<<< Received: {response_line.strip()}")
                try:
                    return json.loads(response_line)
                except json.JSONDecodeError as e:
                    print(f"Failed to parse response: {e}")
                    return None
            return None
        
        try:
            print("=" * 70)
            print("Testing Memory MCP Server")
            print("=" * 70)
            
            # Test 1: List available tools
            print("\n[Test 1] List available tools")
            response = send_request("tools/list")
            if response and "result" in response:
                tools = response["result"].get("tools", [])
                print(f"✓ Found {len(tools)} tools:")
                for tool in tools:
                    print(f"  - {tool['name']}: {tool['description']}")
            
            # Test 2: Add a memory
            print("\n[Test 2] Add a memory")
            add_params = {
                "name": "memory_add",
                "arguments": {
                    "text": "Python is a great programming language for data science",
                    "user_id": "user123",
                    "project_id": "project_ai",
                    "kind": "fact",
                    "importance": 85,
                }
            }
            response = send_request("tools/call", add_params, id_num=2)
            if response and "result" in response:
                result = response["result"]
                if result.get("success"):
                    memory_id = result["memory"]["id"]
                    print(f"✓ Memory added with ID: {memory_id}")
                else:
                    print(f"✗ Failed to add memory")
            
            # Test 3: Add another memory
            print("\n[Test 3] Add another memory")
            add_params2 = {
                "name": "memory_add",
                "arguments": {
                    "text": "Rust provides memory safety without garbage collection",
                    "user_id": "user123",
                    "project_id": "project_ai",
                    "kind": "fact",
                    "importance": 90,
                }
            }
            response = send_request("tools/call", add_params2, id_num=3)
            if response and "result" in response:
                result = response["result"]
                if result.get("success"):
                    print(f"✓ Second memory added")
                else:
                    print(f"✗ Failed to add second memory")
            
            # Test 4: Query memories
            print("\n[Test 4] Query memories for 'programming'")
            query_params = {
                "name": "memory_query",
                "arguments": {
                    "query": "programming languages",
                    "user_id": "user123",
                    "project_id": "project_ai",
                    "limit": 5,
                }
            }
            response = send_request("tools/call", query_params, id_num=4)
            if response and "result" in response:
                result = response["result"]
                if result.get("success"):
                    count = result.get("count", 0)
                    print(f"✓ Found {count} relevant memories:")
                    for mem in result.get("memories", []):
                        print(f"  - [{mem['kind']}] {mem['text'][:50]}... (relevance: {mem['relevance_score']:.2f}, importance: {mem['importance']})")
                else:
                    print(f"✗ Query failed")
            
            # Test 5: Invalid request
            print("\n[Test 5] Invalid method (should error)")
            response = send_request("invalid/method", id_num=5)
            if response and "error" in response:
                print(f"✓ Got expected error: {response['error']['message']}")
            
            print("\n" + "=" * 70)
            print("Tests completed!")
            print("=" * 70)
            
        finally:
            process.stdin.close()
            process.terminate()
            process.wait(timeout=5)


if __name__ == "__main__":
    # First, check if the binary exists
    binary_path = Path("./target/debug/ai-memory-mcp")
    if not binary_path.exists():
        print(f"Error: Binary not found at {binary_path}")
        print("Run 'cargo build' first")
        sys.exit(1)
    
    run_server_test()
