//! `widgets::collapsible` and `collapsible_group!`.

use iced::Widget;
use iced::widget::{column, text};
use iced::{Element, Task};

use widgets::collapsible::{self, collapsible};
use widgets::collapsible_group;

use crate::ui::section;

#[derive(Debug, Clone)]
pub enum Message {
    Toggled(bool),
}

#[derive(Debug, Default)]
pub struct State {
    last: Option<bool>,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Toggled(open) => self.last = Some(open),
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "Standalone",
                "The widget keeps its own open/closed state, so a page full of \
                 these needs no state in the app at all. `on_toggle` is there \
                 for when you want to know, not because the widget needs you to.",
                column![
                    collapsible(
                        "Help",
                        body(&[
                            "The header is clickable by default.",
                            "`header_clickable(false)` limits it to the chevron.",
                        ]),
                    )
                    .on_toggle(Message::Toggled),
                    collapsible("Starts open", body(&["`.expanded(true)` opens it initially."]))
                        .expanded(true),
                ]
                .spacing(10),
            ),
            section(
                "Group",
                "A `collapsible_group!` is an accordion: opening one closes the \
                 rest, so the section headings stay on screen together.",
                collapsible_group![
                    collapsible(
                        "General",
                        body(&["Theme: follows the cog menu", "Language: English"]),
                    ),
                    collapsible(
                        "Advanced",
                        body(&["Debug overlay: off", "Cache size: 100MB"]),
                    ),
                    collapsible(
                        "Privacy",
                        body(&["Analytics: disabled", "Crash reports: enabled"]),
                    ),
                ]
                .spacing(10.0),
            ),
            section(
                "Styles",
                "The built-in palettes, which key off iced's semantic colors \
                 rather than the M3 scheme.",
                collapsible_group![
                    collapsible("Primary", body(&["collapsible::primary"]))
                        .style(collapsible::primary),
                    collapsible("Success", body(&["collapsible::success"]))
                        .style(collapsible::success),
                    collapsible("Warning", body(&["collapsible::warning"]))
                        .style(collapsible::warning),
                    collapsible("Danger", body(&["collapsible::danger"]))
                        .style(collapsible::danger),
                ]
                .spacing(10.0),
            ),
            section(
                "Reported",
                "The last toggle from the standalone section.",
                text(match self.last {
                    Some(true) => "opened",
                    Some(false) => "closed",
                    None => "—",
                }),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}

fn body<'a>(lines: &'a [&'a str]) -> Element<'a, Message> {
    column(lines.iter().map(|line| text(*line).size(13).boxed()))
        .spacing(6)
        .padding(15)
        .boxed()
}
