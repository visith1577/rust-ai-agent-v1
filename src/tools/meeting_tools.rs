use rmcp::model::{ClientCapabilities, ClientInfo, Implementation, InitializeRequestParam, Tool};
use rmcp::service::RunningService;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::{RoleClient, ServiceExt};

pub async fn create_connection() -> Result<(Vec<Tool>, RunningService<RoleClient, InitializeRequestParam>), anyhow::Error>{
    let transport = StreamableHttpClientTransport::from_uri("<MCP_SERVER_URL>");
    let client_info = ClientInfo {
        protocol_version: Default::default(),
        capabilities: ClientCapabilities::default(),
        client_info: Implementation {
            name: "google-meeting-tools".to_string(),
            version: "0.13.0".to_string(),
        },
    };

    let client = client_info.serve(transport).await.inspect_err(|e| {
        tracing::error!("client error: {:?}", e);
    })?;

    // Initialize
    let server_info = client.peer_info();
    tracing::info!("Connected to server: {server_info:#?}");

    // List tools
    let tools: Vec<Tool> = client.list_tools(Default::default()).await?.tools;
     
    Ok((tools, client))
}