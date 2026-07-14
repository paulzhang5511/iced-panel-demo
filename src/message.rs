// 消息定义
// 两层结构：应用级消息 + 面板级消息
// 面板级消息通过 PaneAction 携带目标面板 ID，实现精确派发

use iced::widget::pane_grid;

/// 应用级消息
#[derive(Debug, Clone)]
pub enum Message {
    // --- 面板网格操作 (应用级) ---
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

    // --- 面板内部操作 (派发到具体面板) ---
    PaneAction {
        pane: pane_grid::Pane,
        action: PaneMessage,
    },
}

/// 面板级消息 — 每种面板类型有自己的消息变体
/// 面板的 update 方法各自只处理属于自己的变体
#[derive(Debug, Clone)]
pub enum PaneMessage {
    // Counter
    CounterIncrement,
    CounterDecrement,
    CounterReset,

    // Text
    TextChanged(String),

    // Color
    ColorRChanged(u8),
    ColorGChanged(u8),
    ColorBChanged(u8),
    ColorRandomize,
}
