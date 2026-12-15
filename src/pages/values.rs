//! `slider`, `vertical_slider`, and `progress_bar`.

use iced::Widget;
use iced::widget::{column, progress_bar, row, slider, text, vertical_slider};
use iced::{Center, Element, Fill, Task};

use material_theme::{progress_bar as m3_progress, slider as m3_slider};

use crate::ui::{labelled, section, with_readout};

#[derive(Debug, Clone)]
pub enum Message {
    Continuous(f32),
    Stepped(f32),
    Vertical(f32),
}

#[derive(Debug)]
pub struct State {
    continuous: f32,
    stepped: f32,
    vertical: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            continuous: 42.0,
            stepped: 3.0,
            vertical: 60.0,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Continuous(value) => self.continuous = value,
            Message::Stepped(value) => self.stepped = value,
            Message::Vertical(value) => self.vertical = value,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "Slider",
                "Continuous over its range. The M3 style draws the filled half \
                 in the primary role and the rest in a container tone.",
                with_readout(
                    slider(0.0..=100.0, self.continuous, Message::Continuous)
                        .style(m3_slider::primary)
                        .width(Fill),
                    format!("{:.1}", self.continuous),
                ),
            ),
            section(
                "Stepped",
                "A `step` quantises the value, so the handle snaps and the \
                 readout stays on whole units.",
                with_readout(
                    slider(0.0..=10.0, self.stepped, Message::Stepped)
                        .step(1.0)
                        .style(m3_slider::primary)
                        .width(Fill),
                    format!("{:.0} / 10", self.stepped),
                ),
            ),
            section(
                "Disabled",
                "No `on_change` means no interaction — the handle still shows \
                 the value, dimmed.",
                slider(0.0..=100.0, self.continuous, Message::Continuous)
                    .style(m3_slider::disabled)
                    .width(Fill),
            ),
            section(
                "Vertical",
                "The same control on the other axis, for where a horizontal \
                 track will not fit — a mixer strip, a sidebar.",
                row![
                    labelled(
                        "vertical_slider",
                        vertical_slider(0.0..=100.0, self.vertical, Message::Vertical)
                            .style(m3_slider::primary)
                            .height(140),
                    ),
                    text(format!("{:.1}", self.vertical)).font(iced::Font::MONOSPACE),
                ]
                .spacing(16)
                .align_y(Center),
            ),
            section(
                "Progress bar",
                "The read-only counterpart. It tracks the slider above so you \
                 can see the two share a range.",
                column![
                    progress_bar(0.0..=100.0, self.continuous).style(m3_progress::primary),
                    progress_bar(0.0..=100.0, 100.0 - self.continuous)
                        .style(m3_progress::primary)
                        .girth(4),
                ]
                .spacing(12),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}
