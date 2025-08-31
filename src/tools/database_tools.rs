use async_openai::{Client, Embeddings, config::OpenAIConfig, types::CreateEmbeddingRequestArgs};
use qdrant_client::{
    Qdrant,
    qdrant::{
        PayloadIncludeSelector, SearchPoints, WithPayloadSelector,
        with_payload_selector::SelectorOptions,
    },
};
use rig::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize)]
pub struct SearchArgs {
    pub query: String,
}

#[derive(Debug, thiserror::Error)]
#[error("Database error")]
pub struct DatabaseError;

#[derive(Deserialize, Serialize)]
pub struct SearchDatabase {
    #[serde(skip)]
    client: Option<Qdrant>,
    #[serde(skip)]
    embedding: Client<OpenAIConfig>,
}

impl SearchDatabase {
    pub fn new(client: Option<Qdrant>, embedding: Client<OpenAIConfig>) -> Self {
        Self { client, embedding }
    }
}

impl Tool for SearchDatabase {
    const NAME: &'static str = "search_database";
    type Error = DatabaseError;
    type Args = SearchArgs;
    type Output = Vec<String>;

    async fn definition(&self, _prompt: String) -> rig::completion::ToolDefinition {
        ToolDefinition {
            name: "search_database".to_string(),
            description: "search and retrieve related documents from database".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "list of string to query vector database on"
                    }
                },
                "required": ["query"],
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let collection_name = "test-open-2".to_string();

        let client = match &self.client {
            Some(client) => client,
            None => return Err(DatabaseError),
        };

        // create embeddings
        let request = CreateEmbeddingRequestArgs::default()
            .model("text-embedding-3-small")
            .input(args.query)
            .dimensions(1536u32)
            .build()
            .expect("error in embedding request");

        let embeddings_result = Embeddings::new(&self.embedding)
            .create(request)
            .await
            .expect("embedding failed");

        let embedding = &embeddings_result.data.first().unwrap().embedding;

        let payload_selector = WithPayloadSelector {
            selector_options: Some(SelectorOptions::Include(PayloadIncludeSelector::new(vec![
                "content".to_string(),
                "source.uri".to_string(),
                "source.name".to_string(),
                "publishedDate".to_string(),
            ]))),
        };

        let search_points = SearchPoints {
            collection_name: collection_name,
            vector: embedding.to_owned(),
            limit: 10,
            with_payload: Some(payload_selector),
            ..Default::default()
        };

        let search_result = client
            .search_points(search_points)
            .await
            .expect("failed to query vector database");
        
        let result = search_result.result.into_iter().next();

        match result {
            Some(res) => {
                let content_strings: Vec<String> = res
                    .payload
                    .into_iter()
                    .map(|(_, value)| format!("{:?}", value))
                    .collect();
                Ok(content_strings)
            }
            None => Err(DatabaseError),
        }
    }
}
