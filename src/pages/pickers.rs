//! `pick_list` and `combo_box` — one of many, by list or by search.

use iced::Widget;
use iced::widget::{column, combo_box, pick_list};
use iced::{Element, Task};

use material_theme::{menu as m3_menu, pick_list as m3_pick_list};

use crate::ui::{section, with_readout};

const LANGUAGES: &[&str] = &[
    "Rust",
    "Zig",
    "OCaml",
    "Haskell",
    "Elm",
    "Gleam",
    "Roc",
    "Koka",
    "Idris",
    "Lean",
];

#[derive(Debug, Clone)]
pub enum Message {
    Picked(&'static str),
    Outlined(&'static str),
    Searched(&'static str),
}

#[derive(Debug)]
pub struct State {
    picked: Option<&'static str>,
    outlined: Option<&'static str>,
    searched: Option<&'static str>,
    /// `combo_box` keeps its filtering and highlight in a state the app owns,
    /// because the widget is rebuilt from scratch every `view`.
    options: combo_box::State<&'static str>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            picked: Some("Rust"),
            outlined: None,
            searched: None,
            options: combo_box::State::new(LANGUAGES.to_vec()),
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Picked(value) => self.picked = Some(value),
            Message::Outlined(value) => self.outlined = Some(value),
            Message::Searched(value) => self.searched = Some(value),
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "Pick list",
                "A closed set, short enough to read at a glance. The overlay \
                 panel takes its own style, so it matches the field.",
                with_readout(
                    pick_list(self.picked, LANGUAGES, |value| value.to_string())
                        .on_select(Message::Picked)
                        .placeholder("Choose a language")
                        .style(m3_pick_list::filled)
                        .menu_style(m3_menu::default)
                        .width(260),
                    self.picked.unwrap_or("—"),
                ),
            ),
            section(
                "Outlined",
                "The same widget in M3's outlined field treatment, for use on a \
                 surface where a filled field would read as a button.",
                with_readout(
                    pick_list(self.outlined, LANGUAGES, |value| value.to_string())
                        .on_select(Message::Outlined)
                        .placeholder("Choose a language")
                        .style(m3_pick_list::outlined)
                        .menu_style(m3_menu::default)
                        .width(260),
                    self.outlined.unwrap_or("—"),
                ),
            ),
            section(
                "Combo box",
                "The same job when the list is too long to scan — typing \
                 filters it, and the arrow keys walk what is left.",
                with_readout(
                    combo_box(
                        &self.options,
                        "Search languages…",
                        self.searched.as_ref(),
                        Message::Searched,
                    )
                    .menu_style(m3_menu::default)
                    .width(260),
                    self.searched.unwrap_or("—"),
                ),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}
