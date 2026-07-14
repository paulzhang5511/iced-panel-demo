// 面板模块 — 派发入口
// 核心设计:
//   - PaneData<T>: 通用属性 + Deref/DerefMut 透传业务方法
//   - dispatch_on! 宏: 消除重复 match 臂，新增面板类型只需改宏调用
//   - PaneMessage: 类型化路由

pub mod color;
pub mod counter;
pub mod text_editor;

use iced::widget::pane_grid;
use iced::widget::{button, column, row, text};
use iced::{Center, Element};
use std::ops::{Deref, DerefMut};

use crate::message::{Message, PaneMessage};

// ========== PaneData: 通用属性 + 业务状态 ==========

#[derive(Clone, Debug)]
pub struct PaneData<T> {
    pub is_pinned: bool,
    pub inner: T,
}

impl<T> PaneData<T> {
    pub fn new(inner: T) -> Self {
        Self {
            is_pinned: false,
            inner,
        }
    }
}

/// 透传到 inner，使 PaneData<CounterPane> 可直接调用 CounterPane 的方法
impl<T> Deref for PaneData<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T> DerefMut for PaneData<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

// ========== dispatch_on! 宏 ==========
// 消除 is_pinned/set_pinned/title/update/view 中的重复 match 臂
// 新增面板类型只需在宏调用处加一行

macro_rules! dispatch_on {
    // 匹配 &self，提取 data 引用
    ($self:expr, $data:ident, $body:expr) => {
        match $self {
            Pane::Counter($data) => $body,
            Pane::Text($data) => $body,
            Pane::Color($data) => $body,
        }
    };
}

// ========== Pane enum ==========

#[derive(Clone, Debug)]
pub enum Pane {
    Counter(PaneData<counter::CounterPane>),
    Text(PaneData<text_editor::TextPane>),
    Color(PaneData<color::ColorPane>),
}

impl Pane {
    // ===== 通用属性 (通过宏消除重复) =====

    pub fn is_pinned(&self) -> bool {
        dispatch_on!(self, d, d.is_pinned)
    }

    pub fn set_pinned(&mut self, pinned: bool) {
        dispatch_on!(self, d, d.is_pinned = pinned)
    }

    pub fn title(&self) -> &str {
        match self {
            Pane::Counter(_) => counter::CounterPane::title(),
            Pane::Text(_) => text_editor::TextPane::title(),
            Pane::Color(_) => color::ColorPane::title(),
        }
    }

    pub fn can_close(&self, total_panes: usize) -> bool {
        total_panes > 1 && !self.is_pinned()
    }

    pub fn next_kind(counter: usize) -> Self {
        match counter % 3 {
            0 => Pane::Counter(PaneData::new(counter::CounterPane::default())),
            1 => Pane::Text(PaneData::new(text_editor::TextPane::default())),
            2 => Pane::Color(PaneData::new(color::ColorPane::default())),
            _ => unreachable!(),
        }
    }

    // ===== 类型化派发 =====

    pub fn update(&mut self, msg: PaneMessage) {
        match (self, msg) {
            (Pane::Counter(d), PaneMessage::Counter(m)) => d.update(m),
            (Pane::Text(d), PaneMessage::Text(m)) => d.update(m),
            (Pane::Color(d), PaneMessage::Color(m)) => d.update(m),
            _ => {}
        }
    }

    pub fn view_content(
        &self,
        id: pane_grid::Pane,
        total_panes: usize,
        is_pinned: bool,
        size: iced::Size,
    ) -> Element<'static, Message> {
        let action_bar = build_action_bar(id, total_panes, is_pinned);

        let content = match self {
            Pane::Counter(d) => d.view(id),
            Pane::Text(d) => d.view(id),
            Pane::Color(d) => d.view(id),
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

// ========== 通用操作栏 ==========

fn build_action_bar(
    pane: pane_grid::Pane,
    total_panes: usize,
    is_pinned: bool,
) -> Element<'static, Message> {
    let split_h = button(text("H-Split").size(12))
        .padding(4)
        .on_press(Message::Split {
            axis: pane_grid::Axis::Horizontal,
            pane,
        });

    let split_v = button(text("V-Split").size(12))
        .padding(4)
        .on_press(Message::Split {
            axis: pane_grid::Axis::Vertical,
            pane,
        });

    let close = if total_panes > 1 && !is_pinned {
        Some(
            button(text("Close").size(12))
                .padding(4)
                .style(button::danger)
                .on_press(Message::Close(pane)),
        )
    } else {
        None
    };

    row![split_h, split_v, close].spacing(5).into()
}
