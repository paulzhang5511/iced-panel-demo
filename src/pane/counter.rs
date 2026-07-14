// 计数器面板 — 自持 state + update + view

use iced::widget::{button, column, row, text};
use iced::{Center, Element};

use crate::message::PaneMessage;

/// 状态
#[derive(Clone, Debug)]
pub struct CounterPane {
    pub value: i32,
    pub is_pinned: bool,
}

impl Default for CounterPane {
    fn default() -> Self {
        Self { value: 0, is_pinned: false }
    }
}

impl CounterPane {
    pub fn update(&mut self, action: &PaneMessage) {
        match action {
            PaneMessage::CounterIncrement => self.value += 1,
            PaneMessage::CounterDecrement => self.value -= 1,
            PaneMessage::CounterReset => self.value = 0,
            _ => {}
        }
    }

    pub fn title() -> &'static str {
        "Counter"
    }

    pub fn view(&self, id: iced::widget::pane_grid::Pane) -> Element<'static, crate::message::Message> {
        use crate::message::Message;

        let value = text!("{}", self.value).size(36);
        let dec = button(text("-").size(20))
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::CounterDecrement });
        let inc = button(text("+").size(20))
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::CounterIncrement });
        let reset = button(text("Reset").size(12))
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::CounterReset });

        column![value, row![dec, inc].spacing(10), reset,]
            .spacing(10)
            .align_x(Center)
            .into()
    }
}
