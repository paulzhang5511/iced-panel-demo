// 颜色面板 — 自持 state + update + view

use iced::widget::{button, column, container, row, text};
use iced::{Center, Color, Element};

use crate::message::PaneMessage;

/// 状态
#[derive(Clone, Debug)]
pub struct ColorPane {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub is_pinned: bool,
}

impl Default for ColorPane {
    fn default() -> Self {
        Self { r: 100, g: 149, b: 237, is_pinned: false }
    }
}

impl ColorPane {
    pub fn update(&mut self, action: &PaneMessage) {
        match action {
            PaneMessage::ColorRChanged(v) => self.r = *v,
            PaneMessage::ColorGChanged(v) => self.g = *v,
            PaneMessage::ColorBChanged(v) => self.b = *v,
            PaneMessage::ColorRandomize => {
                self.r = rand_byte();
                self.g = rand_byte();
                self.b = rand_byte();
            }
            _ => {}
        }
    }

    pub fn title() -> &'static str {
        "Color"
    }

    pub fn view(&self, id: iced::widget::pane_grid::Pane) -> Element<'static, crate::message::Message> {
        use crate::message::Message;

        let bg_color = Color::from_rgb8(self.r, self.g, self.b);
        let color_display = container(text!("rgb({}, {}, {})", self.r, self.g, self.b).size(16))
            .style(move |_theme| container::Style {
                background: Some(bg_color.into()),
                ..Default::default()
            })
            .padding(20)
            .width(200)
            .align_x(Center);

        let randomize = button(text("Randomize").size(12))
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::ColorRandomize });

        let r_up = button(text("R+").size(11)).padding(2)
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::ColorRChanged(self.r.saturating_add(10)) });
        let g_up = button(text("G+").size(11)).padding(2)
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::ColorGChanged(self.g.saturating_add(10)) });
        let b_up = button(text("B+").size(11)).padding(2)
            .on_press(Message::PaneAction { pane: id, action: PaneMessage::ColorBChanged(self.b.saturating_add(10)) });

        column![color_display, row![r_up, g_up, b_up].spacing(5), randomize,]
            .spacing(8)
            .align_x(Center)
            .into()
    }
}

fn rand_byte() -> u8 {
    use std::time::SystemTime;
    let t = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    (t % 256) as u8
}
