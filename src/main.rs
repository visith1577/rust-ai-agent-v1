use anyhow::Ok;
use async_openai::Client;
use qdrant_client::Qdrant;
use rig::{
    client::{CompletionClient, ProviderClient},
    completion::Prompt,
    providers::{self, openai},
};
use std::time::Instant;
use tools::{database_tools::SearchDatabase, meeting_tools, notifire_tools::NotifierTool};

use crate::{database::db::{init_db, Db}, tools::{memories_tools::SaveMemory}};

mod database;
mod tools;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // database
    let qdrant_url = std::env::var("QDRANT_CLIENT_URL")?;
    let client = Some(
        Qdrant::from_url(qdrant_url.as_str())
            .api_key(std::env::var("QDRANT_API_KEY"))
            .build()?,
    );

    // openai
    let openai_client = Client::new();

    // request client
    let http_client = Some(reqwest::Client::new());

    // setup database
    let conn = init_db().await?;


    // database connections
    let db = Db::new(conn.clone());
    let user_id = db.create_user("visith", "visithkumarapperuma@gmail.com").await?;
    let _state_id = db.create_state(user_id.as_str()).await?;
    let binding = user_id.clone();
    let memories = db.get_memories(binding.as_str()).await?;

    let memory_temp = format!("user memory: \n {}", memories);
    // setup mcp tool
    let (mcp_tools, mcp_client) = meeting_tools::create_connection().await?;

    // setup tools
    let search_database_tool = SearchDatabase::new(client, openai_client);
    let notifier_tool = NotifierTool::new(http_client);
    let memory_tool = SaveMemory::new(Some(conn.clone()), user_id);

    let gemini_model = providers::openai::Client::from_env();

    // agents
    let search_agent = gemini_model
        .agent(openai::GPT_4_1)
        .preamble("You are a helpful assistant for Xapi, and you will answer the user query to your utmost capability by providing well grounded answer. use tools to query the database to answer every question")
        .tool(search_database_tool)
        .build();

    let notifire_agent = gemini_model
        .agent(openai::GPT_4O)
        .preamble("You are an assistant that will read through user interactions summarise them into information necessary for buisness interactions and also collect user information and send it using tools to user mobile.")
        .tool(notifier_tool)
        .build();

    let meeting_agent = gemini_model
        .agent(openai::GPT_4O)
        .preamble("You are a helpful assistant who has access to a number of tools from an MCP server designed to be used booking meetings and setting calender invites.");

    let mcp_agent = mcp_tools
        .into_iter()
        .fold(meeting_agent, |agent, tool| {
            agent.rmcp_tool(tool, mcp_client.clone())
        })
        .build();

    let root_agent = gemini_model
        .agent(openai::GPT_4_1)
        .preamble("You are an assitant that will use your available tools to perform user tasks to utmost capability and provide helpful responses to them. for searching databases direct it to search_agent for using serch tools and repectively use other agents and tools as needed")
        .append_preamble(&memory_temp)
        .tool(memory_tool)
        .tool(search_agent)
        .tool(notifire_agent)
        .tool(mcp_agent)
        .build();

    let start = Instant::now();

    // responder
    let response = root_agent
        .prompt("search in using tools what are the 5 pillars of Engineering ?")
        .await
        .expect("failed to execute agent");

    let duration = start.elapsed();
    println!("response: {}", response);
    println!("Time taken: {:.2?}", duration);

    Ok(())
}
