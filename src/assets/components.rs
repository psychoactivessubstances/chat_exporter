use serenity::model::prelude::*;

pub struct Component {
    pub menu_div_id: i32,
}

impl Component {
    pub fn new() -> Self {
        Self {
            menu_div_id: 0,
        }
    }
    
    pub fn format_component(&mut self, component: &ActionRow) -> String {
        let mut html = String::new();
        
        html.push_str(r#"<div class="chatlog__components">"#);
        
        for action_row in &component.components {
            match action_row {
                ActionRowComponent::Button(button) => {
                    html.push_str(&self.format_button(button));
                }
                ActionRowComponent::SelectMenu(menu) => {
                    html.push_str(&self.format_select_menu(menu));
                }
                _ => {}
            }
        }
        
        html.push_str(r#"</div>"#);
        html
    }
    
    fn format_button(&self, button: &Button) -> String {
        let style_class = "chatlog__component-button--secondary";
        
        format!(
            r#"<div class="chatlog__component chatlog__component-button {}">
                {}
                <span class="chatlog__component-button-label">{}</span>
            </div>"#,
            style_class,
            if let Some(emoji) = &button.emoji {
                match emoji {
                    ReactionType::Unicode(unicode) => format!(r#"<span class="chatlog__component-button-emoji">{}</span>"#, unicode),
                    ReactionType::Custom { name, .. } => format!(r#"<span class="chatlog__component-button-emoji">{}</span>"#, 
                        name.as_deref().unwrap_or("")),
                    _ => String::new(),
                }
            } else {
                String::new()
            },
            button.label.as_deref().unwrap_or("Button")
        )
    }
    
    fn format_select_menu(&mut self, menu: &SelectMenu) -> String {
        self.menu_div_id += 1;
        
        let options_html: String = menu.options.iter().map(|option| {
            format!(
                r#"<option value="{}">{}</option>"#,
                option.value,
                html_escape::encode_text(&option.label)
            )
        }).collect();
        
        format!(
            r#"<div class="chatlog__component chatlog__component-select-menu">
                <select class="chatlog__component-select" id="select-{}" disabled>
                    {}
                </select>
            </div>"#,
            self.menu_div_id,
            options_html
        )
    }
}

impl Default for Component {
    fn default() -> Self {
        Self::new()
    }
}
