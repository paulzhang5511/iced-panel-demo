// pane_grid 学习 Demo
// 演示 iced 0.14 中 pane_grid 控件的核心功能:
//   1. 分割面板 (水平/垂直)
//   2. 关闭面板
//   3. 拖拽重排面板
//   4. 拖拽调整面板大小
//   5. 焦点追踪 (点击/键盘切换)
//   6. 固定面板 (Pin/Unpin)
//   7. 最大化/恢复面板
//   8. 键盘快捷键

use iced::keyboard;
use iced::widget::pane_grid::{self, PaneGrid};
use iced::widget::{
    button, center_y, column, container, responsive, row, scrollable, text,
};
use iced::{Center, Color, Element, Fill, Size, Subscription};

pub fn main() -> iced::Result {
    iced::application(Example::default, Example::update, Example::view)
        .title("Pane Grid Demo")
        .subscription(Example::subscription)
        .run()
}

// ========== 应用状态 ==========

struct Example {
    panes: pane_grid::State<Pane>,
    panes_created: usize,
    focus: Option<pane_grid::Pane>,
}

// ========== 消息定义 ==========

#[derive(Debug, Clone, Copy)]
enum Message {
    // 分割指定面板
    Split(pane_grid::Axis, pane_grid::Pane),
    // 分割当前聚焦的面板 (键盘快捷键触发)
    SplitFocused(pane_grid::Axis),
    // 切换焦点到相邻面板 (方向键触发)
    FocusAdjacent(pane_grid::Direction),
    // 点击面板获得焦点
    Clicked(pane_grid::Pane),
    // 拖拽面板事件
    Dragged(pane_grid::DragEvent),
    // 调整面板大小事件
    Resized(pane_grid::ResizeEvent),
    // 切换面板固定状态
    TogglePin(pane_grid::Pane),
    // 最大化面板
    Maximize(pane_grid::Pane),
    // 恢复最大化
    Restore,
    // 关闭面板
    Close(pane_grid::Pane),
    // 关闭当前聚焦面板 (键盘快捷键触发)
    CloseFocused,
}

// ========== 面板数据 ==========

#[derive(Clone, Copy)]
struct Pane {
    id: usize,
    is_pinned: bool,
}

impl Pane {
    fn new(id: usize) -> Self {
        Self {
            id,
            is_pinned: false,
        }
    }
}

// ========== 核心逻辑 ==========

impl Example {
    fn new() -> Self {
        // 创建初始面板，State::new 返回 (state, first_pane)
        let (panes, _) = pane_grid::State::new(Pane::new(0));
        Example {
            panes,
            panes_created: 1,
            focus: None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            // 分割指定面板: 沿 axis 方向将 pane 一分为二，新面板内容为 Pane::new(id)
            Message::Split(axis, pane) => {
                let result =
                    self.panes.split(axis, pane, Pane::new(self.panes_created));
                if let Some((new_pane, _)) = result {
                    self.focus = Some(new_pane);
                }
                self.panes_created += 1;
            }

            // 分割当前聚焦的面板
            Message::SplitFocused(axis) => {
                if let Some(pane) = self.focus {
                    let result =
                        self.panes.split(axis, pane, Pane::new(self.panes_created));
                    if let Some((new_pane, _)) = result {
                        self.focus = Some(new_pane);
                    }
                    self.panes_created += 1;
                }
            }

            // 切换焦点到相邻面板
            Message::FocusAdjacent(direction) => {
                if let Some(pane) = self.focus
                    && let Some(adjacent) = self.panes.adjacent(pane, direction)
                {
                    self.focus = Some(adjacent);
                }
            }

            // 点击面板获取焦点
            Message::Clicked(pane) => {
                self.focus = Some(pane);
            }

            // 调整分割线位置: split 是分割线标识, ratio 是新的分割比例
            Message::Resized(pane_grid::ResizeEvent { split, ratio }) => {
                self.panes.resize(split, ratio);
            }

            // 拖拽放下: 将 pane 移动到 target 位置
            Message::Dragged(pane_grid::DragEvent::Dropped { pane, target }) => {
                self.panes.drop(pane, target);
            }
            Message::Dragged(_) => {}

            // 切换面板固定状态 (固定的面板不能关闭/拖拽)
            Message::TogglePin(pane) => {
                if let Some(Pane { is_pinned, .. }) = self.panes.get_mut(pane) {
                    *is_pinned = !*is_pinned;
                }
            }

            // 最大化面板
            Message::Maximize(pane) => {
                self.panes.maximize(pane);
            }

            // 恢复最大化
            Message::Restore => {
                self.panes.restore();
            }

            // 关闭面板，close 返回被关闭面板的兄弟面板
            Message::Close(pane) => {
                if let Some((_, sibling)) = self.panes.close(pane) {
                    self.focus = Some(sibling);
                }
            }

            // 关闭当前聚焦面板 (固定面板不可关闭)
            Message::CloseFocused => {
                if let Some(pane) = self.focus
                    && let Some(Pane { is_pinned, .. }) = self.panes.get(pane)
                    && !is_pinned
                    && let Some((_, sibling)) = self.panes.close(pane)
                {
                    self.focus = Some(sibling);
                }
            }
        }
    }

    // 键盘快捷键订阅
    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| {
            let keyboard::Event::KeyPressed { key, modifiers, .. } = event
            else {
                return None;
            };
            // 仅响应 Command/Ctrl + 快捷键
            if !modifiers.command() {
                return None;
            }
            handle_hotkey(key)
        })
    }

    fn view(&self) -> Element<'_, Message> {
        let focus = self.focus;
        let total_panes = self.panes.len();

        // 创建 PaneGrid 视图
        // 回调参数: pane_id, pane_data, is_maximized
        let pane_grid = PaneGrid::new(&self.panes, |id, pane, is_maximized| {
            let is_focused = focus == Some(id);

            // --- 标题栏左侧: 固定按钮 + 面板ID ---
            let pin_button = button(
                text(if pane.is_pinned { "Unpin" } else { "Pin" }).size(14),
            )
            .on_press(Message::TogglePin(id))
            .padding(3);

            let title = row![
                pin_button,
                "Pane",
                text(pane.id.to_string()).color(if is_focused {
                    PANE_ID_COLOR_FOCUSED
                } else {
                    PANE_ID_COLOR_UNFOCUSED
                }),
            ]
            .spacing(5);

            // --- 标题栏: 包含标题和控件 (最大化/关闭) ---
            let title_bar = pane_grid::TitleBar::new(title)
                .controls(pane_grid::Controls::dynamic(
                    view_controls(id, total_panes, pane.is_pinned, is_maximized),
                    button(text("X").size(14))
                        .style(button::danger)
                        .padding(3)
                        .on_press_maybe(
                            if total_panes > 1 && !pane.is_pinned {
                                Some(Message::Close(id))
                            } else {
                                None
                            },
                        ),
                ))
                .padding(10)
                .style(if is_focused {
                    style::title_bar_focused
                } else {
                    style::title_bar_active
                });

            // --- 面板内容: 响应式布局，显示尺寸和操作按钮 ---
            pane_grid::Content::new(responsive(move |size| {
                view_content(id, total_panes, pane.is_pinned, size)
            }))
            .title_bar(title_bar)
            .style(if is_focused {
                style::pane_focused
            } else {
                style::pane_active
            })
        })
        .width(Fill)
        .height(Fill)
        .spacing(10)
        .on_click(Message::Clicked)       // 点击切换焦点
        .on_drag(Message::Dragged)         // 拖拽重排
        .on_resize(10, Message::Resized);   // 拖拽分割线调整大小 (10=分割线宽度)

        container(pane_grid).padding(10).into()
    }
}

impl Default for Example {
    fn default() -> Self {
        Example::new()
    }
}

// ========== 辅助函数 ==========

// 面板ID颜色
const PANE_ID_COLOR_UNFOCUSED: Color = Color::from_rgb(
    0xFF as f32 / 255.0,
    0xC7 as f32 / 255.0,
    0xC7 as f32 / 255.0,
);
const PANE_ID_COLOR_FOCUSED: Color = Color::from_rgb(
    0xFF as f32 / 255.0,
    0x47 as f32 / 255.0,
    0x47 as f32 / 255.0,
);

// 键盘快捷键处理
// Cmd+V = 垂直分割, Cmd+H = 水平分割, Cmd+W = 关闭
// Cmd+方向键 = 切换焦点
fn handle_hotkey(key: keyboard::Key) -> Option<Message> {
    use keyboard::key::{self, Key};
    use pane_grid::{Axis, Direction};

    match key.as_ref() {
        Key::Character("v") => Some(Message::SplitFocused(Axis::Vertical)),
        Key::Character("h") => Some(Message::SplitFocused(Axis::Horizontal)),
        Key::Character("w") => Some(Message::CloseFocused),
        Key::Named(key) => {
            let direction = match key {
                key::Named::ArrowUp => Some(Direction::Up),
                key::Named::ArrowDown => Some(Direction::Down),
                key::Named::ArrowLeft => Some(Direction::Left),
                key::Named::ArrowRight => Some(Direction::Right),
                _ => None,
            };
            direction.map(Message::FocusAdjacent)
        }
        _ => None,
    }
}

// 面板内容视图: 显示快捷键提示、尺寸信息和操作按钮
fn view_content<'a>(
    pane: pane_grid::Pane,
    total_panes: usize,
    is_pinned: bool,
    size: Size,
) -> Element<'a, Message> {
    let split_h = button(
        text("Split horizontally").width(Fill).align_x(Center).size(16),
    )
    .width(Fill)
    .padding(8)
    .on_press(Message::Split(pane_grid::Axis::Horizontal, pane));

    let split_v = button(
        text("Split vertically").width(Fill).align_x(Center).size(16),
    )
    .width(Fill)
    .padding(8)
    .on_press(Message::Split(pane_grid::Axis::Vertical, pane));

    let close_button = if total_panes > 1 && !is_pinned {
        Some(
            button(text("Close").width(Fill).align_x(Center).size(16))
                .width(Fill)
                .padding(8)
                .on_press(Message::Close(pane))
                .style(button::danger),
        )
    } else {
        None
    };

    let controls = column![split_h, split_v, close_button]
        .spacing(5)
        .max_width(160);

    let shortcuts = column![
        text("Shortcuts:").size(12),
        text("Cmd+V: Split vertical").size(11),
        text("Cmd+H: Split horizontal").size(11),
        text("Cmd+W: Close pane").size(11),
        text("Cmd+Arrow: Focus adjacent").size(11),
    ]
    .spacing(2);

    let content = column![
        text!("{}x{}", size.width as u32, size.height as u32).size(24),
        controls,
        shortcuts,
    ]
    .spacing(10)
    .align_x(Center);

    center_y(scrollable(content)).padding(5).into()
}

// 标题栏控件: 最大化/恢复 + 关闭
fn view_controls<'a>(
    pane: pane_grid::Pane,
    total_panes: usize,
    is_pinned: bool,
    is_maximized: bool,
) -> Element<'a, Message> {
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

// ========== 自定义样式 ==========

mod style {
    use iced::widget::container;
    use iced::{Border, Theme};

    // 未聚焦的标题栏
    pub fn title_bar_active(theme: &Theme) -> container::Style {
        let palette = theme.extended_palette();
        container::Style {
            text_color: Some(palette.background.strong.text),
            background: Some(palette.background.strong.color.into()),
            ..Default::default()
        }
    }

    // 聚焦的标题栏
    pub fn title_bar_focused(theme: &Theme) -> container::Style {
        let palette = theme.extended_palette();
        container::Style {
            text_color: Some(palette.primary.strong.text),
            background: Some(palette.primary.strong.color.into()),
            ..Default::default()
        }
    }

    // 未聚焦的面板
    pub fn pane_active(theme: &Theme) -> container::Style {
        let palette = theme.extended_palette();
        container::Style {
            background: Some(palette.background.weak.color.into()),
            border: Border {
                width: 2.0,
                color: palette.background.strong.color,
                ..Border::default()
            },
            ..Default::default()
        }
    }

    // 聚焦的面板
    pub fn pane_focused(theme: &Theme) -> container::Style {
        let palette = theme.extended_palette();
        container::Style {
            background: Some(palette.background.weak.color.into()),
            border: Border {
                width: 2.0,
                color: palette.primary.strong.color,
                ..Border::default()
            },
            ..Default::default()
        }
    }
}
