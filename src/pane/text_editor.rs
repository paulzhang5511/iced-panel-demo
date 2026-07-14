// 文本编辑面板 — 自持 state + Message + update + view

use iced::widget::{column, text, text_input};
use iced::{Center, Element};

use crate::message::Message;

/// 文本专属消息
#[derive(Debug, Clone)]
pub enum TextMsg {
    ContentChanged(String),
}

/// 文本状态
#[derive(Clone, Debug)]
pub struct TextPane {
    pub content: String,
}

impl Default for TextPane {
    fn default() -> Self {
        Self {
            content: "Hello, Pane Grid!".to_string(),
        }
    }
}

impl TextPane {
    pub fn title() -> &'static str {
        "Text"
    }

    pub fn update(&mut self, msg: TextMsg) {
        let TextMsg::ContentChanged(new) = msg;
        self.content = new;
    }

    pub fn view(&self, id: iced::widget::pane_grid::Pane) -> Element<'static, Message> {
        let content_clone = self.content.clone();
        let input = text_input("Type something...", &self.content)
            .on_input(move |s| Message::pane_action(id, TextMsg::ContentChanged(s)))
            .width(200);

        let display = text(content_clone).size(18);

        column![text("Text Editor").size(14), input, display,]
            .spacing(8)
            .align_x(Center)
            .into()
    }
}
