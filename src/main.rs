// 入口点 — 仅负责启动应用

mod app;
mod message;
mod pane;
mod style;
mod view;

pub fn main() -> iced::Result {
    iced::application(app::App::default, app::App::update, app::App::view)
        .title("Pane Grid Demo")
        .subscription(app::App::subscription)
        .run()
}
