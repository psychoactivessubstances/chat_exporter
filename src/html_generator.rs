pub fn fill_out(template: &str, replacements: &[(&str, &str)]) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = template.to_string();
    
    for (placeholder, value) in replacements {
        let pattern = format!("{{{{{}}}}}", placeholder);
        result = result.replace(&pattern, value);
    }
    
    Ok(result)
}

pub const TOTAL_TEMPLATE: &str = include_str!("../templates/total.html");
pub const META_DATA_TEMPLATE: &str = include_str!("../templates/meta_data.html");
pub const CHANNEL_TOPIC_TEMPLATE: &str = include_str!("../templates/channel_topic.html");
pub const CHANNEL_SUBJECT_TEMPLATE: &str = include_str!("../templates/channel_subject.html");
pub const FANCY_TIME_TEMPLATE: &str = include_str!("../templates/fancy_time.html");
