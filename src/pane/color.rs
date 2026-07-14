// 颜色面板 — 自持 state + Message + update + view

use iced::widget::{button, column, container, row, text};
use iced::{Center, Color, Element};

use crate::message::Message;

/// 颜色专属消息
#[derive(Debug, Clone)]
pub enum ColorMsg {
    RChanged(u8),
    GChanged(u8),
    BChanged(u8),
    Randomize,
}

/// 颜色状态
#[derive(Clone, Debug)]
pub struct ColorPane {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Default for ColorPane {
    fn default() -> Self {
        Self {
            r: 100,
            g: 149,
            b: 237,
        }
    }
}

impl ColorPane {
    pub fn title() -> &'static str {
        "Color"
    }

    pub fn update(&mut self, msg: ColorMsg) {
        match msg {
            ColorMsg::RChanged(v) => self.r = v,
            ColorMsg::GChanged(v) => self.g = v,
            ColorMsg::BChanged(v) => self.b = v,
            ColorMsg::Randomize => {
                self.r = rand_byte();
                self.g = rand_byte();
                self.b = rand_byte();
            }
        }
    }

    pub fn view(&self, id: iced::widget::pane_grid::Pane) -> Element<'static, Message> {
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
            .on_press(Message::pane_action(id, ColorMsg::Randomize));

        let r_up = button(text("R+").size(11))
            .padding(2)
            .on_press(Message::pane_action(
                id,
                ColorMsg::RChanged(self.r.saturating_add(10)),
            ));
        let g_up = button(text("G+").size(11))
            .padding(2)
            .on_press(Message::pane_action(
                id,
                ColorMsg::GChanged(self.g.saturating_add(10)),
            ));
        let b_up = button(text("B+").size(11))
            .padding(2)
            .on_press(Message::pane_action(
                id,
                ColorMsg::BChanged(self.b.saturating_add(10)),
            ));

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
