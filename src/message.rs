// 消息定义
// 两层: 应用级 Message + 面板级 PaneMessage
// PaneMessage 包装各面板专属消息类型，实现类型安全路由

use iced::widget::pane_grid;

use crate::pane::color::ColorMsg;
use crate::pane::counter::CounterMsg;
use crate::pane::text_editor::TextMsg;

/// 应用级消息
#[derive(Debug, Clone)]
pub enum Message {
    // --- 面板网格操作 ---
    Split {
        axis: pane_grid::Axis,
        pane: pane_grid::Pane,
    },
    SplitFocused(pane_grid::Axis),
    Clicked(pane_grid::Pane),
    FocusAdjacent(pane_grid::Direction),
    Dragged(pane_grid::DragEvent),
    Resized(pane_grid::ResizeEvent),
    TogglePin(pane_grid::Pane),
    Maximize(pane_grid::Pane),
    Restore,
    Close(pane_grid::Pane),
    CloseFocused,

    // --- 面板内部操作 ---
    PaneAction {
        pane: pane_grid::Pane,
        action: PaneMessage,
    },
}

impl Message {
    /// 构建面板消息的便捷方法
    pub fn pane_action(pane: pane_grid::Pane, action: impl Into<PaneMessage>) -> Self {
        Message::PaneAction {
            pane,
            action: action.into(),
        }
    }
}

/// 面板级消息 — 包装各面板专属消息
/// 类型精确对应，不再混合无关消息
#[derive(Debug, Clone)]
pub enum PaneMessage {
    Counter(CounterMsg),
    Text(TextMsg),
    Color(ColorMsg),
}

// 自动转换: 子模块消息 → PaneMessage
impl From<CounterMsg> for PaneMessage {
    fn from(msg: CounterMsg) -> Self {
        PaneMessage::Counter(msg)
    }
}

impl From<TextMsg> for PaneMessage {
    fn from(msg: TextMsg) -> Self {
        PaneMessage::Text(msg)
    }
}

impl From<ColorMsg> for PaneMessage {
    fn from(msg: ColorMsg) -> Self {
        PaneMessage::Color(msg)
    }
}
