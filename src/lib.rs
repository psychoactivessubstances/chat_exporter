pub mod transcript;
pub mod message;
pub mod attachment_handler;
pub mod html_generator;
pub mod utils;

use chrono::{DateTime, Utc};
use serenity::model::prelude::*;

pub use attachment_handler::{AttachmentHandler, AttachmentToLocalFileHandler, AttachmentToDiscordChannelHandler};
pub use transcript::*;

pub async fn quick_export(
    channel: &GuildChannel,
    _guild: Option<&Guild>,
    http: &serenity::http::Http,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let transcript = Transcript::new(
        channel.clone(),
        None,
        None,
        "UTC".to_string(),
        true,
        true,
        None,
        None,
        Some(http),
        None,
    );

    transcript.export().await
}

pub async fn export(
    channel: &GuildChannel,
    limit: Option<u64>,
    timezone: Option<String>,
    _guild: Option<&Guild>,
    http: Option<&serenity::http::Http>,
    military_time: Option<bool>,
    fancy_times: Option<bool>,
    before: Option<DateTime<Utc>>,
    after: Option<DateTime<Utc>>,
    attachment_handler: Option<AttachmentHandler>,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let transcript = Transcript::new(
        channel.clone(),
        limit,
        None,
        timezone.unwrap_or_else(|| "UTC".to_string()),
        military_time.unwrap_or(true),
        fancy_times.unwrap_or(true),
        before,
        after,
        http,
        attachment_handler,
    );

    transcript.export().await
}

pub async fn raw_export(
    channel: &GuildChannel,
    messages: Vec<Message>,
    timezone: Option<String>,
    _guild: Option<&Guild>,
    http: Option<&serenity::http::Http>,
    military_time: Option<bool>,
    fancy_times: Option<bool>,
    attachment_handler: Option<AttachmentHandler>,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let transcript = Transcript::new(
        channel.clone(),
        None,
        Some(messages),
        timezone.unwrap_or_else(|| "UTC".to_string()),
        military_time.unwrap_or(true),
        fancy_times.unwrap_or(true),
        None,
        None,
        http,
        attachment_handler,
    );

    transcript.export().await
}

#[derive(Debug)]
pub struct ExportError {
    pub message: String,
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Export Error: {}", self.message)
    }
}

impl std::error::Error for ExportError {}
