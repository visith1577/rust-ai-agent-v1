use std::sync::Arc;

use rig::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};
use serde_json::json;
use turso::Connection;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct MemoryArgs {
    pub user_memory: String,
}

#[derive(Debug, thiserror::Error)]
#[error("Database error")]
pub struct DatabaseError;

#[derive(Deserialize, Serialize)]
pub struct SaveMemory {
    #[serde(skip)]
    conn: Option<Arc<Connection>>,
    #[serde(skip)]
    user_id: String
}

impl SaveMemory {
    pub fn new(conn: Option<Arc<Connection>>, user_id: String) -> Self {
        Self { conn, user_id }
    }
}


impl Tool for SaveMemory {
    const NAME: &'static str = "save_memories";
    type Error = DatabaseError;
    type Args = MemoryArgs;
    type Output = String;

    async fn definition(&self, _prompt: String) -> rig::completion::ToolDefinition {
        ToolDefinition {
            name: "save_memories".to_string(),
            description: "used to save important facts about current user".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "user_memory": {
                        "type": "string",
                        "description": "memory extracted from chat"
                    }
                },
                "required": ["user_memory"],
            })
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let conn = match &self.conn {
            Some(conn) => conn,
            None => return Err(DatabaseError),
        };

        let memory_id = Uuid::new_v4().to_string();

        let _ = conn.execute(
            "INSERT INTO user_memories (memory_id, user_id, memory) VALUES (?1, ?2, ?3)", 
            (memory_id, self.user_id.to_owned(), args.user_memory))
            .await.map_err(|_| DatabaseError)?;

        Ok("saved memory successfully".to_string())
    }
}
