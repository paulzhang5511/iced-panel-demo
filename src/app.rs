// 应用状态与更新逻辑
// 两层派发: 应用级 handler + 面板级 handler
// PaneAction 消息被派发到对应面板的 update 方法

use crate::message::Message;
use crate::pane::Pane;
use crate::view;

use iced::keyboard;
use iced::widget::pane_grid;
use iced::{Element, Subscription};

/// 应用状态
pub struct App {
    pub panes: pane_grid::State<Pane>,
    pub panes_created: usize,
    pub focus: Option<pane_grid::Pane>,
}

impl App {
    pub fn new() -> Self {
        let (panes, _) = pane_grid::State::new(Pane::next_kind(0));
        Self {
            panes,
            panes_created: 1,
            focus: None,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            // 应用级消息 → 独立 handler
            Message::Split { axis, pane } => handle_split(self, axis, pane),
            Message::SplitFocused(axis) => handle_split_focused(self, axis),
            Message::Clicked(pane) => self.focus = Some(pane),
            Message::FocusAdjacent(direction) => handle_focus_adjacent(self, direction),
            Message::Resized(event) => handle_resized(self, event),
            Message::Dragged(event) => handle_dragged(self, event),
            Message::TogglePin(pane) => handle_toggle_pin(self, pane),
            Message::Maximize(pane) => self.panes.maximize(pane),
            Message::Restore => self.panes.restore(),
            Message::Close(pane) => handle_close(self, pane),
            Message::CloseFocused => handle_close_focused(self),

            // 面板级消息 → 派发到具体面板的 update
            Message::PaneAction { pane, action } => {
                if let Some(p) = self.panes.get_mut(pane) {
                    p.update(&action);
                }
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        view::pane_grid_view(&self.panes, self.focus)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| {
            let keyboard::Event::KeyPressed { key, modifiers, .. } = event
            else {
                return None;
            };
            if !modifiers.command() {
                return None;
            }
            handle_hotkey(key)
        })
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

// ========== 应用级 Handler ==========

fn handle_split(app: &mut App, axis: pane_grid::Axis, pane: pane_grid::Pane) {
    let result = app.panes.split(axis, pane, Pane::next_kind(app.panes_created));
    if let Some((new_pane, _)) = result {
        app.focus = Some(new_pane);
    }
    app.panes_created += 1;
}

fn handle_split_focused(app: &mut App, axis: pane_grid::Axis) {
    if let Some(pane) = app.focus {
        handle_split(app, axis, pane);
    }
}

fn handle_focus_adjacent(app: &mut App, direction: pane_grid::Direction) {
    if let Some(pane) = app.focus
        && let Some(adjacent) = app.panes.adjacent(pane, direction)
    {
        app.focus = Some(adjacent);
    }
}

fn handle_resized(app: &mut App, event: pane_grid::ResizeEvent) {
    app.panes.resize(event.split, event.ratio);
}

fn handle_dragged(app: &mut App, event: pane_grid::DragEvent) {
    if let pane_grid::DragEvent::Dropped { pane, target } = event {
        app.panes.drop(pane, target);
    }
}

fn handle_toggle_pin(app: &mut App, pane: pane_grid::Pane) {
    if let Some(p) = app.panes.get_mut(pane) {
        p.set_pinned(!p.is_pinned());
    }
}

fn handle_close(app: &mut App, pane: pane_grid::Pane) {
    if let Some((_, sibling)) = app.panes.close(pane) {
        app.focus = Some(sibling);
    }
}

fn handle_close_focused(app: &mut App) {
    if let Some(pane) = app.focus
        && let Some(p) = app.panes.get(pane)
        && !p.is_pinned()
        && let Some((_, sibling)) = app.panes.close(pane)
    {
        app.focus = Some(sibling);
    }
}

// ========== 键盘快捷键 ==========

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
