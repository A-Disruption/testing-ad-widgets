//! `checkbox`, `radio`, and `toggler` — the three boolean controls.

use iced::Widget;
use iced::widget::{checkbox, column, radio, row, toggler};
use iced::{Element, Task};

use material_theme::{checkbox as m3_checkbox, radio as m3_radio, toggler as m3_toggler};

use crate::ui::{examples, labelled, section, with_readout};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    First,
    Second,
    Third,
}

#[derive(Debug, Clone)]
pub enum Message {
    Checked(bool),
    Toggled(bool),
    Chose(Choice),
}

#[derive(Debug)]
pub struct State {
    checked: bool,
    toggled: bool,
    choice: Choice,
}

impl Default for State {
    fn default() -> Self {
        Self {
            checked: true,
            toggled: true,
            choice: Choice::First,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Checked(checked) => self.checked = checked,
            Message::Toggled(toggled) => self.toggled = toggled,
            Message::Chose(choice) => self.choice = choice,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "Checkbox",
                "For choices that are independent of each other. The M3 style \
                 fills the box with the primary role once it is set.",
                with_readout(
                    checkbox(self.checked)
                        .label("Enabled")
                        .on_toggle(Message::Checked)
                        .style(m3_checkbox::primary),
                    format!("{}", self.checked),
                ),
            ),
            section(
                "Checkbox states",
                "Set, unset, and disabled — a checkbox with no `on_toggle` \
                 still shows its value, it just cannot be changed.",
                examples([
                    labelled(
                        "unset",
                        checkbox(false)
                            .label("Off")
                            .on_toggle(Message::Checked)
                            .style(m3_checkbox::primary),
                    ),
                    labelled(
                        "set",
                        checkbox(true)
                            .label("On")
                            .on_toggle(|_| Message::Checked(false))
                            .style(m3_checkbox::primary),
                    ),
                    labelled(
                        "disabled",
                        checkbox(true).label("Locked").style(m3_checkbox::primary),
                    ),
                ]),
            ),
            section(
                "Radio",
                "For one choice out of a known, small set. Every button in a \
                 group compares against the same `selected` value.",
                with_readout(
                    row![
                        radio("First", Choice::First, Some(self.choice), Message::Chose)
                            .style(m3_radio::primary),
                        radio("Second", Choice::Second, Some(self.choice), Message::Chose)
                            .style(m3_radio::primary),
                        radio("Third", Choice::Third, Some(self.choice), Message::Chose)
                            .style(m3_radio::primary),
                    ]
                    .spacing(16),
                    format!("{:?}", self.choice),
                ),
            ),
            section(
                "Toggler",
                "For a setting that takes effect immediately, where a checkbox \
                 would imply you still have to confirm it.",
                with_readout(
                    toggler(self.toggled)
                        .label("Notifications")
                        .on_toggle(Message::Toggled)
                        .style(m3_toggler::switch),
                    format!("{}", self.toggled),
                ),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}
