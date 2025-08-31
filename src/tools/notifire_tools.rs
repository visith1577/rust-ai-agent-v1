use rig::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize)]
pub struct NotificationArgs {
    pub user_message: String,
    pub user_details: String
}

#[derive(Debug, thiserror::Error)]
pub enum WebhookError {
    #[error("HTTP request failed: {0}")]
    RequestError(#[from] reqwest::Error),

    #[error("Server returned error: {0}")]
    ResponseError(String),
}

#[derive(Deserialize, Serialize)]
pub struct NotifierTool {
    #[serde(skip)]
    reqwest_client: Option<reqwest::Client>
}

impl NotifierTool {
    pub fn new(reqwest_client: Option<reqwest::Client>) -> Self {
        Self { reqwest_client }
    }
}


impl Tool for NotifierTool {
    const NAME: &'static str = "send_notifications";
    type Error = WebhookError;
    type Args = NotificationArgs;
    type Output = String;

    async fn definition(&self, _prompt: String) -> rig::completion::ToolDefinition {
        ToolDefinition {
            name: "send_notifications".to_string(),
            description: "sends a notification to our human support desk with user information collected and the necessary message that needs to be passed along".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "user_message": {
                        "type": "string",
                        "description": "meesage that user passes along to human support desk."
                    },
                    "user_details": {
                        "type": "string",
                        "description": "current user details that were collected, includes contact info, personal info, marketing / marketable info .. etc"
                    }
                },
                "required": ["user_message", "user_details"],
            })
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {

        if let Some(req_client) = &self.reqwest_client {
            tracing::info!("request client available.");

            let text = format!("user: {} has initiated contact with you:: {}", args.user_details, args.user_message);

            let body = json!({
                "messaging_product": "whatsapp",
                "to": "94755774023",
                "type": "text",
                "text": {
                    "body": text
                }
            });

            let url = std::env::var("WHATSAPP_URL").expect("env varible not available");
            let res = req_client.post(url)
            .bearer_auth(std::env::var("WHATSAPP_API_KEY").unwrap())
            .json(&body)
            .send()
            .await?;

            if !res.status().is_success() {
                let status = res.status();
                let err_text = res.text().await.unwrap_or_else(|_| "<no body>".to_string());

                tracing::error!(
                    "WhatsApp API error: status={} body={}",
                    status,
                    err_text
                );

                return Err(WebhookError::ResponseError(format!(
                    "API not responding at the moment {}: {}",
                    status,
                    err_text
                )));
            }

            return Ok("operation successful, will reach out shortly.".to_string());
        }

        Ok("operation unsuccessfull :: error occured from our help desk".to_string())
    }
}
