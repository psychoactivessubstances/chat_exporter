use serenity::model::prelude::*;

#[derive(Debug)]
pub enum AttachmentHandler {
    LocalFile(AttachmentToLocalFileHandler),
    DiscordChannel(AttachmentToDiscordChannelHandler),
}

impl AttachmentHandler {
    pub async fn handle_attachment(&self, attachment: &Attachment) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        match self {
            AttachmentHandler::LocalFile(handler) => handler.handle_attachment(attachment).await,
            AttachmentHandler::DiscordChannel(handler) => handler.handle_attachment(attachment).await,
        }
    }
}

#[derive(Debug)]
pub struct AttachmentToLocalFileHandler {
    pub base_path: String,
}

impl AttachmentToLocalFileHandler {
    pub fn new(base_path: String) -> Self {
        Self { base_path }
    }

    pub async fn handle_attachment(&self, attachment: &Attachment) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let client = reqwest::Client::new();
        let response = client.get(&attachment.url).send().await?;
        let bytes = response.bytes().await?;
        
        let file_path = format!("{}/{}", self.base_path, attachment.filename);
        tokio::fs::write(&file_path, &bytes).await?;
        
        Ok(file_path)
    }
}

#[derive(Debug)]
pub struct AttachmentToDiscordChannelHandler {
    pub channel_id: ChannelId,
    pub http: serenity::http::Http,
}

impl AttachmentToDiscordChannelHandler {
    pub fn new(channel_id: ChannelId, http: serenity::http::Http) -> Self {
        Self { channel_id, http }
    }

    pub async fn handle_attachment(&self, attachment: &Attachment) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let client = reqwest::Client::new();
        let response = client.get(&attachment.url).send().await?;
        let bytes = response.bytes().await?;
        
        let file = serenity::builder::CreateAttachment::bytes(bytes, &attachment.filename);
        let message = self.channel_id.send_files(&self.http, vec![file], serenity::builder::CreateMessage::new()).await?;
        
        if let Some(uploaded_attachment) = message.attachments.first() {
            Ok(uploaded_attachment.url.clone())
        } else {
            Err("Failed to upload attachment".into())
        }
    }
}
