use std::sync::Arc;

use turso::Builder;
use uuid::Uuid;

pub type DbConn = Arc<turso::Connection>;

pub struct Db {
    conn: DbConn,
}

impl Db {
    pub fn new(conn: DbConn) -> Self {
        Self { conn }
    }

    pub async fn create_user(&self, name: &str, email: &str) -> Result<String, anyhow::Error> {
        let user_id = format!("{}:{}", name, email);
        let _ = self
            .conn
            .query(
                "INSERT INTO users (user_id, name, email) VALUES (?1, ?2, ?3)",
                (user_id.as_str(), name, email),
            )
            .await?;

        Ok(user_id)
    }

    pub async fn create_state(&self, user_id: &str) -> Result<String, anyhow::Error> {
        let state_id = Uuid::new_v4().to_string();

        let _ = self
            .conn
            .execute(
                "INSERT INTO user_state (state_id, user_id) VALUES (?1, ?2)",
                (state_id.to_string(), user_id),
            )
            .await?;

        Ok(state_id)
    }

    pub async fn get_memories(&self, user_id: &str) -> Result<String, anyhow::Error> {
        let mut rows = self.conn
            .query(
                "SELECT memory FROM user_memories WHERE user_id = ?1", 
                (user_id, )
            )
            .await?;

        let mut memories = Vec::new();
        while let Ok(Some(row)) = rows.next().await {
            let memory: String = row.get(0)?;
            memories.push(memory);
        }

        Ok(memories.join("\n"))
    }
}

pub async fn init_db() -> turso::Result<DbConn> {
    let db = Builder::new_local("agent.db").build().await?;
    let conn = db.connect()?;

    conn.execute(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            user_id TEXT PRIMARY KEY,
            name TEXT,
            email TEXT UNIQUE,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#,
        (),
    )
    .await?;

    conn.execute(
        r#"
        CREATE TABLE IF NOT EXISTS user_state (
            state_id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
            session_name TEXT,
            summary TEXT,
            state_items JSON,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#,
        (),
    )
    .await?;

    conn.execute(
        r#"
        CREATE TABLE IF NOT EXISTS user_memories (
            memory_id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
            memory TEXT,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#,
        (),
    )
    .await?;

    Ok(Arc::new(conn))
}
