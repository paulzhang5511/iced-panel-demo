// 文本面板 — 自持 state + update + view

use iced::widget::{column, text, text_input};
use iced::{Center, Element};

use crate::message::PaneMessage;

/// 状态
#[derive(Clone, Debug)]
pub struct TextPane {
    pub content: String,
    pub is_pinned: bool,
}

impl Default for TextPane {
    fn default() -> Self {
        Self {
            content: "Hello, Pane Grid!".to_string(),
            is_pinned: false,
        }
    }
}

impl TextPane {
    pub fn update(&mut self, action: &PaneMessage) {
        if let PaneMessage::TextChanged(new_text) = action {
            self.content = new_text.clone();
        }
    }

    pub fn title() -> &'static str {
        "Text"
    }

    pub fn view(&self, id: iced::widget::pane_grid::Pane) -> Element<'static, crate::message::Message> {
        use crate::message::Message;

        let content_clone = self.content.clone();
        let input = text_input("Type something...", &self.content)
            .on_input(move |s| Message::PaneAction {
                pane: id,
                action: PaneMessage::TextChanged(s),
            })
            .width(200);

        let display = text(content_clone).size(18);

        column![text("Text Editor").size(14), input, display,]
            .spacing(8)
            .align_x(Center)
            .into()
    }
}
