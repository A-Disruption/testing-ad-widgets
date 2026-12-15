//! `text_input` and `text_editor`.

use iced::Widget;
use iced::widget::{column, text_editor, text_input};
use iced::{Element, Fill, Task};

use material_theme::{text_editor as m3_editor, text_input as m3_input};

use crate::ui::section;

#[derive(Debug, Clone)]
pub enum Message {
    Filled(String),
    Outlined(String),
    Secret(String),
    Submitted,
    Edited(text_editor::Action),
}

#[derive(Debug)]
pub struct State {
    filled: String,
    outlined: String,
    secret: String,
    submitted: bool,
    /// The editor owns a rope and a cursor, so unlike `text_input` it cannot be
    /// rebuilt from a `String` each frame.
    content: text_editor::Content,
}

impl Default for State {
    fn default() -> Self {
        Self {
            filled: String::new(),
            outlined: String::new(),
            secret: String::new(),
            submitted: false,
            content: text_editor::Content::with_text(
                "The editor keeps its own rope and cursor.\n\n\
                 Selection, multi-line editing, and undo all work here, and \
                 the `Action` it emits is what you apply back to the content.",
            ),
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Filled(value) => {
                self.filled = value;
                self.submitted = false;
            }
            Message::Outlined(value) => self.outlined = value,
            Message::Secret(value) => self.secret = value,
            Message::Submitted => self.submitted = true,
            Message::Edited(action) => self.content.perform(action),
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let hint = if self.submitted {
            "submitted"
        } else {
            "press Enter to submit"
        };

        column![
            section(
                "Filled",
                "M3's default field: a tinted container with the label inside \
                 it, for forms on a plain surface.",
                column![
                    text_input("Your name", &self.filled)
                        .on_input(Message::Filled)
                        .on_submit(Message::Submitted)
                        .style(m3_input::filled)
                        .width(Fill),
                    iced::widget::text(hint).size(12),
                ]
                .spacing(6),
            ),
            section(
                "Outlined",
                "The lower-emphasis alternative, for fields on a surface that \
                 already has containers of its own.",
                text_input("Email address", &self.outlined)
                    .on_input(Message::Outlined)
                    .style(m3_input::outlined)
                    .width(Fill),
            ),
            section(
                "Secure and disabled",
                "`secure` masks the content. A field with no `on_input` is \
                 disabled — it still shows its value.",
                column![
                    text_input("Password", &self.secret)
                        .on_input(Message::Secret)
                        .secure(true)
                        .style(m3_input::outlined)
                        .width(Fill),
                    text_input("Read only", "cannot be edited")
                        .style(m3_input::outlined)
                        .width(Fill),
                ]
                .spacing(12),
            ),
            section(
                "Text editor",
                "Multi-line, with its own scrolling and selection. It reports \
                 an `Action` rather than a new `String`, so edits stay cheap on \
                 large documents.",
                text_editor(&self.content)
                    .on_action(Message::Edited)
                    .style(m3_editor::outlined)
                    .height(180),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}
