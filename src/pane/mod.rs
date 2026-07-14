// 面板模块 — enum 派发入口
// 新增面板类型只需: 加 mod 声明 + enum 变体 + 派发分支

pub mod color;
pub mod counter;
pub mod text;

use iced::widget::pane_grid;
use iced::Element;

use crate::message::{Message, PaneMessage};

/// 面板类型枚举 — 每种面板自持状态
#[derive(Clone, Debug)]
pub enum Pane {
    Counter(counter::CounterPane),
    Text(text::TextPane),
    Color(color::ColorPane),
}

impl Pane {
    // ===== 通用属性 =====

    pub fn is_pinned(&self) -> bool {
        match self {
            Pane::Counter(p) => p.is_pinned,
            Pane::Text(p) => p.is_pinned,
            Pane::Color(p) => p.is_pinned,
        }
    }

    pub fn set_pinned(&mut self, pinned: bool) {
        match self {
            Pane::Counter(p) => p.is_pinned = pinned,
            Pane::Text(p) => p.is_pinned = pinned,
            Pane::Color(p) => p.is_pinned = pinned,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Pane::Counter(_) => counter::CounterPane::title(),
            Pane::Text(_) => text::TextPane::title(),
            Pane::Color(_) => color::ColorPane::title(),
        }
    }

    pub fn can_close(&self, total_panes: usize) -> bool {
        total_panes > 1 && !self.is_pinned()
    }

    /// 轮询创建下一种面板
    pub fn next_kind(counter: usize) -> Self {
        match counter % 3 {
            0 => Pane::Counter(counter::CounterPane::default()),
            1 => Pane::Text(text::TextPane::default()),
            2 => Pane::Color(color::ColorPane::default()),
            _ => unreachable!(),
        }
    }

    // ===== 派发到子模块 =====

    pub fn update(&mut self, action: &PaneMessage) {
        match self {
            Pane::Counter(p) => p.update(action),
            Pane::Text(p) => p.update(action),
            Pane::Color(p) => p.update(action),
        }
    }

    pub fn view_content(
        &self,
        id: pane_grid::Pane,
        total_panes: usize,
        is_pinned: bool,
        size: iced::Size,
    ) -> Element<'static, Message> {
        use iced::widget::{column, text};
        use iced::Center;

        // 通用操作栏
        let action_bar = super::view::build_action_bar(id, total_panes, is_pinned);

        // 面板专属视图 (派发)
        let content = match self {
            Pane::Counter(p) => p.view(id),
            Pane::Text(p) => p.view(id),
            Pane::Color(p) => p.view(id),
        };

        column![
            text!("{}x{}", size.width as u32, size.height as u32).size(16),
            action_bar,
            content,
        ]
        .spacing(8)
        .align_x(Center)
        .into()
    }
}
