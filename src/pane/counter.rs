// 计数器面板 — 自持 state + Message + update + view
// is_pinned 由外层 PaneData 管理，此模块只关注自身业务

use iced::widget::{button, column, row, text};
use iced::{Center, Element};

use crate::message::Message;

/// 计数器专属消息
#[derive(Debug, Clone)]
pub enum CounterMsg {
    Increment,
    Decrement,
    Reset,
}

/// 计数器状态 (不含 is_pinned)
#[derive(Clone, Debug, Default)]
pub struct CounterPane {
    pub value: i32,
}

impl CounterPane {
    pub fn title() -> &'static str {
        "Counter"
    }

    pub fn update(&mut self, msg: CounterMsg) {
        match msg {
            CounterMsg::Increment => self.value += 1,
            CounterMsg::Decrement => self.value -= 1,
            CounterMsg::Reset => self.value = 0,
        }
    }

    pub fn view(&self, id: iced::widget::pane_grid::Pane) -> Element<'static, Message> {
        let value = text!("{}", self.value).size(36);
        let dec =
            button(text("-").size(20)).on_press(Message::pane_action(id, CounterMsg::Decrement));
        let inc =
            button(text("+").size(20)).on_press(Message::pane_action(id, CounterMsg::Increment));
        let reset =
            button(text("Reset").size(12)).on_press(Message::pane_action(id, CounterMsg::Reset));

        column![value, row![dec, inc].spacing(10), reset,]
            .spacing(10)
            .align_x(Center)
            .into()
    }
}
