use crate::memory::model::{Memory, MemoryKind, NewMemory};
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

/// Trait for memory persistence
#[async_trait::async_trait]
pub trait MemoryStore: Send + Sync {
    /// Store a new memory
    async fn add_memory(&self, new_memory: NewMemory) -> Result<Memory>;

    /// Retrieve a memory by ID
    #[allow(dead_code)]
    async fn get_memory(&self, id: &str) -> Result<Option<Memory>>;

    /// List all memories for a user/project
    #[allow(dead_code)]
    async fn list_memories(
        &self,
        user_id: &str,
        project_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<Memory>>;

    /// Delete a memory
    #[allow(dead_code)]
    async fn delete_memory(&self, id: &str) -> Result<bool>;
}

/// SQLite-based memory store
pub struct SqliteMemoryStore {
    conn: Mutex<Connection>,
}

impl SqliteMemoryStore {
    /// Create a new SQLite memory store (or open existing)
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path.as_ref())?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        Ok(store)
    }

    /// Create an in-memory SQLite store (for testing)
    #[allow(dead_code)]
    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS memories (
                id TEXT PRIMARY KEY,
                text TEXT NOT NULL,
                user_id TEXT NOT NULL,
                project_id TEXT NOT NULL,
                kind TEXT NOT NULL,
                importance INTEGER NOT NULL,
                created_at REAL NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_user_project 
              ON memories(user_id, project_id);
            CREATE INDEX IF NOT EXISTS idx_importance 
              ON memories(importance DESC);",
        )?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl MemoryStore for SqliteMemoryStore {
    async fn add_memory(&self, new_memory: NewMemory) -> Result<Memory> {
        let memory = new_memory.into_memory();
        let conn = self.conn.lock().unwrap();

        let created_at = memory
            .created_at
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs_f64();

        conn.execute(
            "INSERT INTO memories (id, text, user_id, project_id, kind, importance, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                &memory.id,
                &memory.text,
                &memory.user_id,
                &memory.project_id,
                memory.kind.as_str(),
                memory.importance as i32,
                created_at,
            ],
        )?;

        Ok(memory)
    }

    async fn get_memory(&self, id: &str) -> Result<Option<Memory>> {
        let conn = self.conn.lock().unwrap();
        let row = conn.query_row(
            "SELECT id, text, user_id, project_id, kind, importance, created_at
             FROM memories WHERE id = ?1",
            [id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, f64>(6)?,
                ))
            },
        ).optional()?;

        if let Some((id, text, user_id, project_id, kind_str, importance, created_at)) = row {
            let kind = MemoryKind::from_str(&kind_str)
                .ok_or_else(|| anyhow::anyhow!("Invalid memory kind: {}", kind_str))?;
            let created_at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(created_at);
            Ok(Some(Memory {
                id,
                text,
                user_id,
                project_id,
                kind,
                importance,
                created_at,
            }))
        } else {
            Ok(None)
        }
    }

    async fn list_memories(
        &self,
        user_id: &str,
        project_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<Memory>> {
        let conn = self.conn.lock().unwrap();
        let limit_str = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();
        let query = format!(
            "SELECT id, text, user_id, project_id, kind, importance, created_at
             FROM memories 
             WHERE user_id = ?1 AND project_id = ?2
             ORDER BY created_at DESC{}",
            limit_str
        );

        let mut stmt = conn.prepare(&query)?;
        let memories = stmt
            .query_map([user_id, project_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, f64>(6)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let mut results = Vec::new();
        for (id, text, user_id, project_id, kind_str, importance, created_at) in memories {
            let kind = MemoryKind::from_str(&kind_str)
                .ok_or_else(|| anyhow::anyhow!("Invalid memory kind: {}", kind_str))?;
            let created_at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(created_at);
            results.push(Memory {
                id,
                text,
                user_id,
                project_id,
                kind,
                importance,
                created_at,
            });
        }

        Ok(results)
    }

    async fn delete_memory(&self, id: &str) -> Result<bool> {
        let conn = self.conn.lock().unwrap();
        let rows_affected = conn.execute("DELETE FROM memories WHERE id = ?1", [id])?;
        Ok(rows_affected > 0)
    }
}
