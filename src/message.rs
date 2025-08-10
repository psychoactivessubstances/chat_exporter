use chrono_tz::Tz;
use serenity::model::prelude::*;
use std::collections::HashMap;
use crate::attachment_handler::AttachmentHandler;
use crate::utils::DiscordUtils;

pub async fn gather_messages(
    messages: &[Message],
    _channel: &GuildChannel,
    timezone: &str,
    military_time: bool,
    attachment_handler: &Option<AttachmentHandler>,
) -> Result<(String, HashMap<UserId, (String, i64, bool, String, u32, Option<i64>, String)>), Box<dyn std::error::Error + Send + Sync>> {
    let mut message_html = String::new();
    let mut meta_data: HashMap<UserId, (String, i64, bool, String, u32, Option<i64>, String)> = HashMap::new();
    
    let tz: Tz = timezone.parse().unwrap_or(chrono_tz::UTC);
    let mut last_author_id: Option<UserId> = None;
    let mut last_message_time: Option<chrono::DateTime<chrono::Utc>> = None;

    for message in messages {
        let entry = meta_data.entry(message.author.id).or_insert_with(|| {
            (
                message.author.tag(),
                message.author.id.created_at().unix_timestamp(),
                message.author.bot,
                message.author.avatar_url().unwrap_or_else(|| DiscordUtils::default_avatar()),
                0,
                None,
                message.author.name.clone(),
            )
        });
        entry.4 += 1;

        let timestamp_utc = chrono::DateTime::from_timestamp(message.timestamp.unix_timestamp(), 0)
            .unwrap_or_default();
        let timestamp_local = timestamp_utc.with_timezone(&tz);
        let timestamp = if military_time {
            timestamp_local.format("%H:%M").to_string()
        } else {
            timestamp_local.format("%I:%M %p").to_string()
        };

        let is_first_in_group = match (last_author_id, last_message_time) {
            (Some(last_author), Some(last_time)) => {
                message.author.id != last_author || 
                (timestamp_utc.signed_duration_since(last_time).num_minutes() > 5)
            },
            _ => true,
        };

        last_author_id = Some(message.author.id);
        last_message_time = Some(timestamp_utc);

        let mut content = html_escape::encode_text(&message.content).to_string();
        
        content = process_mentions(&content, &message);
        
        let mut attachments_html = String::new();
        for attachment in &message.attachments {
            let attachment_url = if let Some(handler) = attachment_handler {
                match handler.handle_attachment(attachment).await {
                    Ok(local_path) => {
                        if let Some(filename) = std::path::Path::new(&local_path).file_name() {
                            format!("assets/{}", filename.to_string_lossy())
                        } else {
                            attachment.url.clone()
                        }
                    },
                    Err(_) => attachment.url.clone()
                }
            } else {
                attachment.url.clone()
            };
            
            attachments_html.push_str(&format_attachment(attachment, &attachment_url));
        }

        let mut embeds_html = String::new();
        for embed in &message.embeds {
            embeds_html.push_str(&format_embed(embed));
        }

        let mut reactions_html = String::new();
        if !message.reactions.is_empty() {
            reactions_html.push_str(r#"<div class="chatlog__reactions">"#);
            for reaction in &message.reactions {
                reactions_html.push_str(&format_reaction(reaction));
            }
            reactions_html.push_str(r#"</div>"#);
        }
        
        let mut components_html = String::new();
        if !message.components.is_empty() {
            components_html.push_str(r#"<div class="chatlog__components">"#);
            for component in &message.components {
                components_html.push_str(&format_component(component));
            }
            components_html.push_str(r#"</div>"#);
        }
        
        let mut stickers_html = String::new();
        if !message.sticker_items.is_empty() {
            stickers_html.push_str(r#"<div class="chatlog__stickers">"#);
            for sticker in &message.sticker_items {
                stickers_html.push_str(&format_sticker(sticker));
            }
            stickers_html.push_str(r#"</div>"#);
        }

        let message_div = if is_first_in_group {
            format!(
                "<div class=\"chatlog__message chatlog__message--first\" data-message-id=\"{}\" id=\"message-{}\">\
                    <img class=\"chatlog__avatar\" src=\"{}\" alt=\"Avatar\" loading=\"lazy\">\
                    <div class=\"chatlog__header-wrapper\">\
                        <span class=\"chatlog__author\" style=\"color: {};\" title=\"{}\" data-user-id=\"{}\" data-username=\"{}\" data-discriminator=\"#{}\">{}</span>\
                        {}\
                        <span class=\"chatlog__timestamp\">{}</span>\
                    </div>\
                    <div class=\"chatlog__content\">\
                        <div class=\"chatlog__markup\">{}</div>\
                        {}\
                        {}\
                        {}\
                        {}\
                        {}\
                    </div>\
                </div>",
                message.id,
                message.id,
                message.author.avatar_url().unwrap_or_else(|| DiscordUtils::default_avatar()),
                "#ffffff",
                message.author.tag(),
                message.author.id.get(),
                message.author.name,
                "0000",
                message.author.name,
                if message.author.bot { "<span class=\"chatlog__bot-tag\">BOT</span>" } else { "" },
                timestamp,
                content,
                attachments_html,
                embeds_html,
                reactions_html,
                components_html,
                stickers_html
            )
        } else {
            format!(
                "<div class=\"chatlog__message\" data-message-id=\"{}\" data-timestamp=\"{}\" data-user-id=\"{}\" data-username=\"{}\" id=\"message-{}\">\
                    <div class=\"chatlog__content\">\
                        <div class=\"chatlog__markup\">{}</div>\
                        {}\
                        {}\
                        {}\
                        {}\
                        {}\
                    </div>\
                </div>",
                message.id,
                timestamp,
                message.author.id.get(),
                message.author.name,
                message.id,
                content,
                attachments_html,
                embeds_html,
                reactions_html,
                components_html,
                stickers_html
            )
        };

        message_html.push_str(&message_div);
    }

    Ok((message_html, meta_data))
}

fn process_mentions(content: &str, message: &Message) -> String {
    let mut processed = content.to_string();
    
    for user in &message.mentions {
        let mention_pattern = format!("<@{}>", user.id);
        let mention_replacement = format!(r#"<span class="chatlog__mention" title="@{}">@{}</span>"#, user.name, user.name);
        processed = processed.replace(&mention_pattern, &mention_replacement);
        
        let mention_pattern_nick = format!("<@!{}>", user.id);
        processed = processed.replace(&mention_pattern_nick, &mention_replacement);
    }
    
    let channel_regex = regex::Regex::new(r"<#(\d+)>").unwrap();
    processed = channel_regex.replace_all(&processed, r#"<span class="chatlog__mention">#unknown-channel</span>"#).to_string();
    
    let role_regex = regex::Regex::new(r"<@&(\d+)>").unwrap();
    processed = role_regex.replace_all(&processed, r#"<span class="chatlog__mention">@unknown-role</span>"#).to_string();
    
    processed
}

fn format_attachment(attachment: &Attachment, url: &str) -> String {
    if attachment.content_type.as_ref().map(|ct| ct.starts_with("image/")).unwrap_or(false) {
        format!(
            r#"<div class="chatlog__attachment">
                <img class="chatlog__attachment-media" src="{}" alt="{}" loading="lazy" onclick="openImageModal(this)">
            </div>"#,
            url, attachment.filename
        )
    } else {
        let file_size = if attachment.size > 1024 * 1024 {
            format!("{:.1} MB", attachment.size as f64 / (1024.0 * 1024.0))
        } else if attachment.size > 1024 {
            format!("{:.1} KB", attachment.size as f64 / 1024.0)
        } else {
            format!("{} bytes", attachment.size)
        };
        
        format!(
            r#"<div class="chatlog__attachment">
                <div class="chatlog__attachment-generic">
                    <div class="chatlog__attachment-generic-icon">📄</div>
                    <div class="chatlog__attachment-generic-info">
                        <div class="chatlog__attachment-generic-name">{}</div>
                        <div class="chatlog__attachment-generic-size">{}</div>
                    </div>
                </div>
            </div>"#,
            attachment.filename, file_size
        )
    }
}

fn format_embed(embed: &Embed) -> String {
    let mut embed_html = String::new();
    
    embed_html.push_str(r#"<div class="chatlog__embed">"#);
    
    if let Some(color) = embed.colour {
        embed_html.push_str(&format!(r#"<div class="chatlog__embed-color-pill" style="background-color: #{:06x};"></div>"#, color.0));
    }
    
    embed_html.push_str(r#"<div class="chatlog__embed-content-container">"#);
    
    if let Some(author) = &embed.author {
        embed_html.push_str(&format!(
            r#"<div class="chatlog__embed-author">
                {}
                <span class="chatlog__embed-author-name">{}</span>
            </div>"#,
            if let Some(icon_url) = &author.icon_url {
                format!(r#"<img class="chatlog__embed-author-icon" src="{}" alt="Author icon">"#, icon_url)
            } else {
                String::new()
            },
            html_escape::encode_text(&author.name)
        ));
    }
    
    if let Some(title) = &embed.title {
        embed_html.push_str(&format!(
            r#"<div class="chatlog__embed-title">{}</div>"#,
            html_escape::encode_text(title)
        ));
    }
    
    if let Some(description) = &embed.description {
        embed_html.push_str(&format!(
            r#"<div class="chatlog__embed-description">{}</div>"#,
            html_escape::encode_text(description)
        ));
    }
    
    if !embed.fields.is_empty() {
        embed_html.push_str(r#"<div class="chatlog__embed-fields">"#);
        for field in &embed.fields {
            embed_html.push_str(&format!(
                r#"<div class="chatlog__embed-field {}">
                    <div class="chatlog__embed-field-name">{}</div>
                    <div class="chatlog__embed-field-value">{}</div>
                </div>"#,
                if field.inline { "chatlog__embed-field--inline" } else { "" },
                html_escape::encode_text(&field.name),
                html_escape::encode_text(&field.value)
            ));
        }
        embed_html.push_str(r#"</div>"#);
    }
    
    if let Some(image) = &embed.image {
        embed_html.push_str(&format!(
            r#"<div class="chatlog__embed-image-container">
                <img class="chatlog__embed-image" src="{}" alt="Embed image" loading="lazy">
            </div>"#,
            image.url
        ));
    }
    
    if let Some(thumbnail) = &embed.thumbnail {
        embed_html.push_str(&format!(
            r#"<div class="chatlog__embed-thumbnail-container">
                <img class="chatlog__embed-thumbnail" src="{}" alt="Embed thumbnail" loading="lazy">
            </div>"#,
            thumbnail.url
        ));
    }
    
    if let Some(footer) = &embed.footer {
        embed_html.push_str(&format!(
            r#"<div class="chatlog__embed-footer">
                {}
                <span class="chatlog__embed-footer-text">{}</span>
            </div>"#,
            if let Some(icon_url) = &footer.icon_url {
                format!(r#"<img class="chatlog__embed-footer-icon" src="{}" alt="Footer icon">"#, icon_url)
            } else {
                String::new()
            },
            html_escape::encode_text(&footer.text)
        ));
    }
    
    embed_html.push_str(r#"</div></div>"#);
    
    embed_html
}

fn format_reaction(reaction: &MessageReaction) -> String {
    format!(
        r#"<div class="chatlog__reaction">
            <img class="chatlog__emoji" src="{}" alt="{}">
            <span class="chatlog__reaction-count">{}</span>
        </div>"#,
        match &reaction.reaction_type {
            ReactionType::Unicode(emoji) => format!("https://twemoji.maxcdn.com/v/latest/72x72/{}.png", 
                emoji.chars().map(|c| format!("{:x}", c as u32)).collect::<Vec<_>>().join("-")),
            ReactionType::Custom { id, .. } => format!("https://cdn.discordapp.com/emojis/{}.png", id),
            _ => "".to_string(),
        },
        match &reaction.reaction_type {
            ReactionType::Unicode(emoji) => emoji.clone(),
            ReactionType::Custom { name, .. } => name.as_deref().unwrap_or("unknown").to_string(),
            _ => "unknown".to_string(),
        },
        reaction.count
    )
}

fn format_component(component: &ActionRow) -> String {
    let mut component_html = String::new();
    
    component_html.push_str(r#"<div class="chatlog__action-row">"#);
    
    for component in &component.components {
        match component {
            ActionRowComponent::Button(button) => {
                component_html.push_str(&format_button(button));
            },
            ActionRowComponent::SelectMenu(select) => {
                component_html.push_str(&format_select_menu(select));
            },
            ActionRowComponent::InputText(input) => {
                component_html.push_str(&format_input_text(input));
            },
            _ => {
                component_html.push_str(r#"<div class="chatlog__component-unsupported">Unsupported Component</div>"#);
            }
        }
    }
    
    component_html.push_str(r#"</div>"#);
    component_html
}

fn format_button(button: &Button) -> String {
    let emoji_html = if let Some(emoji) = &button.emoji {
        match emoji {
            ReactionType::Unicode(unicode) => format!(r#"<span class="chatlog__button-emoji">{}</span>"#, unicode),
            ReactionType::Custom { id, name, .. } => format!(
                r#"<img class="chatlog__button-emoji" src="https://cdn.discordapp.com/emojis/{}.png" alt="{}">"#,
                id, name.as_deref().unwrap_or("emoji")
            ),
            _ => String::new(),
        }
    } else {
        String::new()
    };
    
    let label = button.label.as_deref().unwrap_or("Button");
    let disabled = button.disabled;
    let disabled_class = if disabled { " chatlog__button--disabled" } else { "" };
    
    format!(
        r#"<div class="chatlog__button chatlog__button--secondary{}">
            {}
            <span class="chatlog__button-label">{}</span>
        </div>"#,
        disabled_class, emoji_html, html_escape::encode_text(label)
    )
}

fn format_select_menu(select: &SelectMenu) -> String {
    let placeholder = select.placeholder.as_deref().unwrap_or("Make a selection...");
    
    format!(
        r#"<div class="chatlog__select-menu">
            <div class="chatlog__select-placeholder">{}</div>
            <div class="chatlog__select-arrow">▼</div>
        </div>"#,
        html_escape::encode_text(placeholder)
    )
}

fn format_input_text(input: &InputText) -> String {
    let placeholder = input.placeholder.as_deref().unwrap_or("");
    let value = input.value.as_deref().unwrap_or("");
    let min_length = input.min_length.unwrap_or(0);
    let max_length = input.max_length.unwrap_or(4000);
    
    let style_class = match input.style {
        Some(serenity::model::application::InputTextStyle::Short) => "chatlog__input--short",
        Some(serenity::model::application::InputTextStyle::Paragraph) => "chatlog__input--paragraph",
        _ => "chatlog__input--short",
    };
    
    format!(
        r#"<div class="chatlog__input-text {}">
            <div class="chatlog__input-label">{}</div>
            <div class="chatlog__input-field">
                <input type="text" placeholder="{}" value="{}" minlength="{}" maxlength="{}" readonly>
            </div>
        </div>"#,
        style_class,
        html_escape::encode_text(&input.label.as_deref().unwrap_or("Input")),
        html_escape::encode_text(placeholder),
        html_escape::encode_text(value),
        min_length,
        max_length
    )
}

fn format_sticker(sticker: &StickerItem) -> String {
    let format_type = match sticker.format_type {
        StickerFormatType::Png => "png",
        StickerFormatType::Apng => "png",
        StickerFormatType::Lottie => "json",
        StickerFormatType::Gif => "gif",
        _ => "png",
    };
    
    let sticker_url = format!("https://media.discordapp.net/stickers/{}.{}", sticker.id, format_type);
    
    format!(
        r#"<div class="chatlog__sticker">
            <img class="chatlog__sticker-image" src="{}" alt="{}" title="{}" loading="lazy">
        </div>"#,
        sticker_url,
        html_escape::encode_text(&sticker.name),
        html_escape::encode_text(&sticker.name)
    )
}
