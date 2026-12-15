//! `widgets::toast`.

use iced::Widget;
use iced::time::Duration;
use iced::widget::{button, column, row, space, text};
use iced::{Center, Element, Fill, Task};

use widgets::anchor::Anchor;
use widgets::toast::{Toast, Variant, danger, info, success, toast, toasts, warning};

use material_theme::button as m3_button;

use crate::ui::{examples, labelled, section};

#[derive(Debug, Clone)]
pub enum Message {
    Spawn(Variant, u64),
    Dismiss(u64),
    DismissAll,
    Corner(Anchor),
}

#[derive(Debug)]
struct Notice {
    id: u64,
    variant: Variant,
    body: String,
    timeout: u64,
}

#[derive(Debug)]
pub struct State {
    notices: Vec<Notice>,
    next_id: u64,
    corner: Anchor,
}

impl Default for State {
    fn default() -> Self {
        Self {
            notices: Vec::new(),
            next_id: 1,
            corner: Anchor::BottomRight,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Spawn(variant, timeout) => {
                let id = self.next_id;
                self.next_id += 1;

                self.notices.push(Notice {
                    id,
                    variant,
                    body: format!("{} notice #{id}", label(variant)),
                    timeout,
                });
            }

            Message::Dismiss(id) => self.notices.retain(|notice| notice.id != id),

            Message::DismissAll => self.notices.clear(),

            Message::Corner(anchor) => self.corner = anchor,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let page = column![
            section(
                "Variants",
                "Each carries its own icon and color. A timeout draws a \
                 countdown bar; a zero timeout means it stays until dismissed.",
                examples([
                    labelled("info", spawn("Info · 5s", Variant::Info, 5)),
                    labelled("success", spawn("Success · 3s", Variant::Success, 3)),
                    labelled("warning", spawn("Warning · 7s", Variant::Warning, 7)),
                    labelled("danger", spawn("Danger · 4s", Variant::Danger, 4)),
                    labelled("neutral", spawn("No timeout", Variant::Neutral, 0)),
                ]),
            ),
            section(
                "Stack corner",
                "The host is a list, so the stack grows away from the corner it \
                 is anchored to and re-flows as items expire.",
                examples([
                    labelled("top left", corner(self, "Top left", Anchor::TopLeft)),
                    labelled("top right", corner(self, "Top right", Anchor::TopRight)),
                    labelled("bottom left", corner(self, "Bottom left", Anchor::BottomLeft)),
                    labelled("bottom right", corner(self, "Bottom right", Anchor::BottomRight)),
                ]),
            ),
            section(
                "Showing",
                format!("{} on screen.", self.notices.len()),
                button(text("Dismiss all"))
                    .style(m3_button::outlined)
                    .on_press(Message::DismissAll),
            ),
        ]
        .spacing(16);

        // The toast host reports a zero size, so it can sit at the end of the
        // column without moving anything above it.
        column![page, self.toasts()].boxed()
    }

    fn toasts(&self) -> Element<'_, Message> {
        let items: Vec<Toast<'_, Message>> = self
            .notices
            .iter()
            .map(|notice| {
                let body = row![
                    text(&notice.body),
                    space().width(Fill),
                    button(text("Dismiss").size(12))
                        .style(m3_button::text)
                        .on_press(Message::Dismiss(notice.id)),
                ]
                .align_y(Center);

                let item = match notice.variant {
                    Variant::Info => info(notice.id, body),
                    Variant::Success => success(notice.id, body),
                    Variant::Warning => warning(notice.id, body),
                    Variant::Danger => danger(notice.id, body),
                    Variant::Neutral => toast(notice.id, body),
                }
                .on_close(Message::Dismiss(notice.id));

                if notice.timeout == 0 {
                    item
                } else {
                    item.timeout(Duration::from_secs(notice.timeout))
                }
            })
            .collect();

        toasts(items).anchor(self.corner).boxed()
    }
}

fn label(variant: Variant) -> &'static str {
    match variant {
        Variant::Info => "Info",
        Variant::Success => "Success",
        Variant::Warning => "Warning",
        Variant::Danger => "Danger",
        Variant::Neutral => "Neutral",
    }
}

fn spawn(label: &str, variant: Variant, timeout: u64) -> Element<'_, Message> {
    button(text(label))
        .style(m3_button::tonal)
        .on_press(Message::Spawn(variant, timeout))
        .boxed()
}

fn corner<'a>(state: &State, label: &'a str, anchor: Anchor) -> Element<'a, Message> {
    let is_current = state.corner == anchor;

    button(text(label))
        .style(if is_current {
            m3_button::filled
        } else {
            m3_button::outlined
        })
        .on_press(Message::Corner(anchor))
        .boxed()
}
