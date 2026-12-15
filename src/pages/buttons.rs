//! `iced::widget::button`, wearing the five Material 3 styles.

use iced::Widget;
use iced::widget::{button, column, text};
use iced::{Element, Task};

use material_theme::button as m3;

use crate::ui::{examples, labelled, section};

#[derive(Debug, Clone)]
pub enum Message {
    Pressed(&'static str),
}

#[derive(Debug, Default)]
pub struct State {
    last: Option<&'static str>,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Pressed(label) => self.last = Some(label),
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let pressed = match self.last {
            Some(label) => format!("last pressed: {label}"),
            None => "nothing pressed yet".to_owned(),
        };

        column![
            section(
                "Material 3 styles",
                "The M3 emphasis ladder, loudest first. Every one of these is a \
                 stock iced button — only the style function differs.",
                examples([
                    labelled("filled", m3_button("Filled", m3::filled)),
                    labelled("tonal", m3_button("Tonal", m3::tonal)),
                    labelled("elevated", m3_button("Elevated", m3::elevated)),
                    labelled("outlined", m3_button("Outlined", m3::outlined)),
                    labelled("text", m3_button("Text", m3::text)),
                ]),
            ),
            section(
                "Disabled",
                "A button with no `on_press` is disabled. M3 flattens every \
                 style to the same treatment, because a disabled control should \
                 not still be advertising its emphasis.",
                examples([
                    labelled("filled", disabled("Filled", m3::filled)),
                    labelled("tonal", disabled("Tonal", m3::tonal)),
                    labelled("elevated", disabled("Elevated", m3::elevated)),
                    labelled("outlined", disabled("Outlined", m3::outlined)),
                    labelled("text", disabled("Text", m3::text)),
                ]),
            ),
            section(
                "iced's own styles",
                "For comparison: the built-in styles, which key off iced's \
                 palette rather than an M3 scheme.",
                examples([
                    labelled("primary", m3_button("Primary", button::primary)),
                    labelled("secondary", m3_button("Secondary", button::secondary)),
                    labelled("success", m3_button("Success", button::success)),
                    labelled("warning", m3_button("Warning", button::warning)),
                    labelled("danger", m3_button("Danger", button::danger)),
                    labelled("text", m3_button("Text", button::text)),
                ]),
            ),
            section("Result", "What the buttons above reported.", text(pressed)),
        ]
        .spacing(16)
        .boxed()
    }
}

fn m3_button<'a>(
    label: &'static str,
    style: impl Fn(&iced::Theme, button::Status) -> button::Style + 'a,
) -> Element<'a, Message> {
    button(text(label))
        .style(style)
        .on_press(Message::Pressed(label))
        .boxed()
}

fn disabled<'a>(
    label: &'static str,
    style: impl Fn(&iced::Theme, button::Status) -> button::Style + 'a,
) -> Element<'a, Message> {
    button(text(label)).style(style).boxed()
}
