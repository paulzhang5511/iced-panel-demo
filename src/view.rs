// 视图构建逻辑
// 仅负责面板网格通用部分 (标题栏/操作栏/布局)
// 各面板专属视图由各自的 pane 子模块提供

use crate::message::Message;
use crate::pane::Pane;
use crate::style;

use iced::widget::pane_grid::{self, PaneGrid};
use iced::widget::{button, container, responsive, row, text};
use iced::{Center, Element, Fill};

/// 构建整个 PaneGrid 视图
pub fn pane_grid_view(
    panes: &pane_grid::State<Pane>,
    focus: Option<pane_grid::Pane>,
) -> Element<'_, Message> {
    let total_panes = panes.len();

    let grid = PaneGrid::new(panes, |id, pane, is_maximized| {
        let is_focused = focus == Some(id);
        build_pane(id, pane, is_focused, is_maximized, total_panes)
    })
    .width(Fill)
    .height(Fill)
    .spacing(10)
    .on_click(Message::Clicked)
    .on_drag(Message::Dragged)
    .on_resize(10, Message::Resized);

    container(grid).padding(10).into()
}

/// 构建单个面板 (标题栏 + 内容)
fn build_pane(
    id: pane_grid::Pane,
    pane: &Pane,
    is_focused: bool,
    is_maximized: bool,
    total_panes: usize,
) -> pane_grid::Content<'_, Message> {
    let title_bar = build_title_bar(id, pane, is_focused, is_maximized, total_panes);
    let is_pinned = pane.is_pinned();

    pane_grid::Content::new(responsive(move |size| {
        pane.view_content(id, total_panes, is_pinned, size)
    }))
    .title_bar(title_bar)
    .style(if is_focused {
        style::pane_focused
    } else {
        style::pane_active
    })
}

/// 构建标题栏 (通用，所有面板共享)
fn build_title_bar(
    id: pane_grid::Pane,
    pane: &Pane,
    is_focused: bool,
    is_maximized: bool,
    total_panes: usize,
) -> pane_grid::TitleBar<'_, Message> {
    let pin_button = button(text(if pane.is_pinned() { "Unpin" } else { "Pin" }).size(14))
        .on_press(Message::TogglePin(id))
        .padding(3);

    let title = row![pin_button, text(pane.title()).size(14),]
        .spacing(5)
        .align_y(Center);

    pane_grid::TitleBar::new(title)
        .controls(pane_grid::Controls::dynamic(
            title_bar_controls(id, total_panes, pane.is_pinned(), is_maximized),
            button(text("X").size(14))
                .style(button::danger)
                .padding(3)
                .on_press_maybe(if pane.can_close(total_panes) {
                    Some(Message::Close(id))
                } else {
                    None
                }),
        ))
        .padding(10)
        .style(if is_focused {
            style::title_bar_focused
        } else {
            style::title_bar_active
        })
}

/// 标题栏右侧控件 (通用)
fn title_bar_controls(
    pane: pane_grid::Pane,
    total_panes: usize,
    is_pinned: bool,
    is_maximized: bool,
) -> Element<'static, Message> {
    let maximize = if total_panes > 1 {
        let (label, message) = if is_maximized {
            ("Restore", Message::Restore)
        } else {
            ("Maximize", Message::Maximize(pane))
        };
        Some(
            button(text(label).size(14))
                .style(button::secondary)
                .padding(3)
                .on_press(message),
        )
    } else {
        None
    };

    let close = button(text("Close").size(14))
        .style(button::danger)
        .padding(3)
        .on_press_maybe(if total_panes > 1 && !is_pinned {
            Some(Message::Close(pane))
        } else {
            None
        });

    row![maximize, close].spacing(5).into()
}

/// 通用操作栏 (供 pane/mod.rs 调用)
pub fn build_action_bar(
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
