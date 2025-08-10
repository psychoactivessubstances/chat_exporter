pub struct DiscordUtils;

impl DiscordUtils {
    pub fn default_avatar() -> String {
        "https://cdn.discordapp.com/embed/avatars/0.png".to_string()
    }
    
    pub fn logo() -> String {
        "https://discord.com/assets/2c21aeda16de354ba5334551a883b481.png".to_string()
    }
    
    pub fn format_timestamp(timestamp: chrono::DateTime<chrono::Utc>, timezone: &str, military_time: bool) -> String {
        let tz: chrono_tz::Tz = timezone.parse().unwrap_or(chrono_tz::UTC);
        let local_time = timestamp.with_timezone(&tz);
        
        if military_time {
            local_time.format("%H:%M").to_string()
        } else {
            local_time.format("%I:%M %p").to_string()
        }
    }
}
