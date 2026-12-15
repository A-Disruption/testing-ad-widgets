//! `widgets::date_picker` — the calendar overlay.
//!
//! The widget itself draws nothing in place. It hooks into iced's overlay
//! system and renders the calendar when `is_open` is true, so it has to stay in
//! the tree on every frame — hence the anchors appended at the bottom of
//! [`State::view`].

use iced::Widget;
use iced::widget::{button, column, text, toggler};
use iced::{Element, Task};

use widgets::date_picker::{DateSelection, date_picker};

use crate::ui::{section, with_readout};

#[derive(Debug, Clone)]
pub enum Message {
    OpenSingle,
    CloseSingle,
    SingleChanged(DateSelection),

    OpenRange,
    CloseRange,
    RangeChanged(DateSelection),

    ShowTimeToggled(bool),
}

#[derive(Debug)]
pub struct State {
    single_open: bool,
    single: DateSelection,

    range_open: bool,
    range: DateSelection,

    show_time: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            single_open: false,
            single: DateSelection::single(),

            range_open: false,
            range: DateSelection::range(),

            show_time: false,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenSingle => self.single_open = true,
            Message::CloseSingle => self.single_open = false,

            // The picker reports the new selection; it does not own it.
            Message::SingleChanged(selection) => self.single = selection,

            Message::OpenRange => self.range_open = true,
            Message::CloseRange => self.range_open = false,
            Message::RangeChanged(selection) => self.range = selection,

            Message::ShowTimeToggled(show) => self.show_time = show,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let single = section(
            "Single date",
            "One date at a time. `show_time` adds an hour/minute strip under \
             the calendar.",
            column![
                with_readout(
                    button(text("Pick a date").size(14)).on_press(Message::OpenSingle),
                    describe(&self.single),
                ),
                toggler(self.show_time)
                    .label("Include a time")
                    .text_size(13)
                    .on_toggle(Message::ShowTimeToggled),
            ]
            .spacing(12),
        );

        let range = section(
            "Date range",
            "Two clicks: the first sets the start, the second the end. They are \
             sorted for you, so you can click them in either order.",
            with_readout(
                button(text("Pick a range").size(14)).on_press(Message::OpenRange),
                describe(&self.range),
            ),
        );

        // The invisible anchors. They must be present every frame, open or not.
        let single_anchor: Element<'_, Message> = if self.show_time {
            date_picker(self.single_open, self.single.clone())
                .show_time()
                .on_change(Message::SingleChanged)
                .on_close(|| Message::CloseSingle)
                .boxed()
        } else {
            date_picker(self.single_open, self.single.clone())
                .on_change(Message::SingleChanged)
                .on_close(|| Message::CloseSingle)
                .boxed()
        };

        let range_anchor: Element<'_, Message> =
            date_picker(self.range_open, self.range.clone())
                .on_change(Message::RangeChanged)
                .on_close(|| Message::CloseRange)
                .boxed();

        column![single, range, single_anchor, range_anchor]
            .spacing(16)
            .boxed()
    }
}

/// A readable summary of a selection, without pulling `chrono` into this crate:
/// the dates are only ever formatted through their `Display`.
fn describe(selection: &DateSelection) -> String {
    match selection {
        DateSelection::Single(None) => "nothing selected".to_owned(),
        DateSelection::Single(Some(date)) => date.to_string(),

        DateSelection::Range { start: None, .. } => "nothing selected".to_owned(),
        DateSelection::Range {
            start: Some(start),
            end: None,
        } => format!("{start} → …"),
        DateSelection::Range {
            start: Some(start),
            end: Some(end),
        } => format!("{start} → {end}"),
    }
}
