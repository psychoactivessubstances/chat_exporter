use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serenity::model::prelude::*;
use std::collections::HashMap;
use crate::attachment_handler::AttachmentHandler;
use crate::message::gather_messages;
use crate::html_generator::*;
use crate::utils::DiscordUtils;

pub struct TranscriptDao {
    pub html: String,
}

pub struct Transcript<'a> {
    pub channel: GuildChannel,
    pub messages: Option<Vec<Message>>,
    pub limit: Option<u64>,
    pub military_time: bool,
    pub fancy_times: bool,
    pub before: Option<DateTime<Utc>>,
    pub after: Option<DateTime<Utc>>,
    pub timezone: String,
    pub http: Option<&'a serenity::http::Http>,
    pub attachment_handler: Option<AttachmentHandler>,
}

impl<'a> Transcript<'a> {
    pub fn new(
        channel: GuildChannel,
        limit: Option<u64>,
        messages: Option<Vec<Message>>,
        timezone: String,
        military_time: bool,
        fancy_times: bool,
        before: Option<DateTime<Utc>>,
        after: Option<DateTime<Utc>>,
        http: Option<&'a serenity::http::Http>,
        attachment_handler: Option<AttachmentHandler>,
    ) -> Self {
        Self {
            channel,
            messages,
            limit,
            military_time,
            fancy_times,
            before,
            after,
            timezone,
            http: http,
            attachment_handler,
        }
    }

    pub async fn export(&self) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let messages = if let Some(msgs) = &self.messages {
            msgs.clone()
        } else {
            if let Some(http) = &self.http {
                let mut fetched_messages = Vec::new();
                
                let mut last_message_id = None;
                let mut remaining_limit = self.limit.unwrap_or(u64::MAX);
                
                while remaining_limit > 0 {
                    let batch_limit = std::cmp::min(remaining_limit, 100);
                    
                    let mut builder = serenity::builder::GetMessages::new().limit(batch_limit as u8);
                    if let Some(before_id) = last_message_id {
                        builder = builder.before(before_id);
                    }
                    if let Some(before_time) = self.before {
                        let timestamp_ms = before_time.timestamp_millis() as u64;
                        let message_id = MessageId::new((timestamp_ms - 1420070400000) << 22);
                        builder = builder.before(message_id);
                    }
                    if let Some(after_time) = self.after {
                        let timestamp_ms = after_time.timestamp_millis() as u64;
                        let message_id = MessageId::new((timestamp_ms - 1420070400000) << 22);
                        builder = builder.after(message_id);
                    }
                    
                    let batch = self.channel.messages(http, builder).await?;
                    
                    if batch.is_empty() {
                        break;
                    }
                    
                    let batch_len = batch.len();
                    last_message_id = batch.last().map(|m| m.id);
                    remaining_limit -= batch_len as u64;
                    fetched_messages.extend(batch);
                    
                    if batch_len < 100 {
                        break;
                    }
                }
                
                if self.after.is_none() {
                    fetched_messages.reverse();
                }
                
                fetched_messages
            } else {
                return Err("HTTP client is required to fetch messages".into());
            }
        };

        self.build_transcript(messages).await
    }

    async fn build_transcript(&self, messages: Vec<Message>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let (message_html, meta_data) = gather_messages(
            &messages,
            &self.channel,
            &self.timezone,
            self.military_time,
            &self.attachment_handler,
        ).await?;

        self.export_transcript(message_html, meta_data, messages.len()).await
    }

    async fn export_transcript(
        &self,
        message_html: String,
        meta_data: HashMap<UserId, (String, i64, bool, String, u32, Option<i64>, String)>,
        message_count: usize,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        
        let guild_icon = DiscordUtils::default_avatar();
        let guild_name = html_escape::encode_text("Unknown Guild");
        
        let timezone: Tz = self.timezone.parse().unwrap_or(chrono_tz::UTC);
        let time_now = if self.military_time {
            chrono::Utc::now()
                .with_timezone(&timezone)
                .format("%e %B %Y at %H:%M:%S (%Z)")
                .to_string()
        } else {
            chrono::Utc::now()
                .with_timezone(&timezone)
                .format("%e %B %Y at %I:%M:%S %p (%Z)")
                .to_string()
        };

        let meta_data_count = meta_data.len();
        let mut meta_data_html = String::new();
        for (user_id, (username, created_timestamp, is_bot, avatar, msg_count, joined_timestamp, display_name)) in meta_data {
            let created_at = chrono::DateTime::from_timestamp(created_timestamp, 0).unwrap_or_default();
            let creation_time = created_at.with_timezone(&timezone).format("%b %d, %Y").to_string();
            let joined_time = joined_timestamp
                .and_then(|j| chrono::DateTime::from_timestamp(j, 0))
                .map(|j| j.with_timezone(&timezone).format("%b %d, %Y").to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            let (clean_username, discriminator) = if username.len() > 5 && username.chars().rev().nth(4) == Some('#') {
                let (name, discrim) = username.split_at(username.len() - 5);
                (name.to_string(), discrim.to_string())
            } else {
                (username.clone(), String::new())
            };

            meta_data_html.push_str(&fill_out(&META_DATA_TEMPLATE, &[
                ("USER_ID", &user_id.to_string()),
                ("USERNAME", &clean_username),
                ("DISCRIMINATOR", &discriminator),
                ("BOT", if is_bot { "true" } else { "false" }),
                ("CREATED_AT", &creation_time),
                ("JOINED_AT", &joined_time),
                ("GUILD_ICON", &guild_icon),
                ("DISCORD_ICON", &DiscordUtils::logo()),
                ("MEMBER_ID", &user_id.to_string()),
                ("USER_AVATAR", &avatar),
                ("DISPLAY", &display_name),
                ("MESSAGE_COUNT", &msg_count.to_string()),
            ])?);
        }

        let channel_creation_time = if self.military_time {
            let timestamp = chrono::DateTime::from_timestamp(self.channel.id.created_at().unix_timestamp(), 0)
                .unwrap_or_default()
                .with_timezone(&timezone);
            timestamp.format("%b %d, %Y (%H:%M:%S)").to_string()
        } else {
            let timestamp = chrono::DateTime::from_timestamp(self.channel.id.created_at().unix_timestamp(), 0)
                .unwrap_or_default()
                .with_timezone(&timezone);
            timestamp.format("%b %d, %Y (%I:%M:%S %p)").to_string()
        };

        let channel_topic_html = if let Some(topic) = &self.channel.topic {
            fill_out(&CHANNEL_TOPIC_TEMPLATE, &[
                ("CHANNEL_TOPIC", &html_escape::encode_text(topic)),
            ])?
        } else {
            String::new()
        };

        let limit_text = if let Some(limit) = self.limit {
            format!("latest {} messages", limit)
        } else {
            "start".to_string()
        };

        let subject = fill_out(&CHANNEL_SUBJECT_TEMPLATE, &[
            ("LIMIT", &limit_text),
            ("CHANNEL_NAME", &self.channel.name),
            ("RAW_CHANNEL_TOPIC", &self.channel.topic.as_deref().unwrap_or("")),
        ])?;

        let fancy_time_html = if self.fancy_times {
            let time_format = if self.military_time { "HH:mm" } else { "hh:mm A" };
            fill_out(&FANCY_TIME_TEMPLATE, &[
                ("TIME_FORMAT", time_format),
                ("TIMEZONE", &self.timezone),
            ])?
        } else {
            String::new()
        };

        let html = fill_out(&TOTAL_TEMPLATE, &[
            ("SERVER_NAME", &guild_name),
            ("GUILD_ID", "0"),
            ("SERVER_AVATAR_URL", &guild_icon),
            ("CHANNEL_NAME", &self.channel.name),
            ("MESSAGE_COUNT", &message_count.to_string()),
            ("MESSAGES", &message_html),
            ("META_DATA", &meta_data_html),
            ("DATE_TIME", &time_now),
            ("SUBJECT", &subject),
            ("CHANNEL_CREATED_AT", &channel_creation_time),
            ("CHANNEL_TOPIC", &channel_topic_html),
            ("CHANNEL_ID", &self.channel.id.to_string()),
            ("MESSAGE_PARTICIPANTS", &meta_data_count.to_string()),
            ("FANCY_TIME", &fancy_time_html),
            ("SERVER_NAME_SAFE", &html_escape::encode_text(&guild_name)),
            ("CHANNEL_NAME_SAFE", &html_escape::encode_text(&self.channel.name)),
        ])?;

        Ok(html)
    }
}
