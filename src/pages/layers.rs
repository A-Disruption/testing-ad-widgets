//! `widgets::layer` — dialogs, sheets, modal windows, and bare layers.

use iced::Widget;
use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill, Task};

use widgets::anchor::Anchor;
use widgets::layer::{dialog, layer, modal, sheet};

use material_theme::button as m3_button;

use crate::ui::{examples, labelled, section};

/// Which surface is on screen. Only one at a time — the whole point of a layer
/// is that it is above everything, so two of them would fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    Dialog,
    Modal,
    SheetLeft,
    SheetBottom,
    Corner,
}

#[derive(Debug, Clone)]
pub enum Message {
    Show(Open),
    Dismiss,
    Confirmed,
}

#[derive(Debug, Default)]
pub struct State {
    open: Option<Open>,
    confirmed: usize,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Show(what) => self.open = Some(what),
            Message::Dismiss => self.open = None,
            Message::Confirmed => {
                self.confirmed += 1;
                self.open = None;
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let page = column![
            section(
                "Dialog",
                "Centred, dimmed, no chrome. It asks a question and goes away — \
                 Escape and a press on the backdrop both dismiss it.",
                examples([labelled(
                    "dialog",
                    open_button("Ask a question", Open::Dialog),
                )]),
            ),
            section(
                "Modal window",
                "A dialog plus a title bar you can drag it by and edges you can \
                 resize from, for a surface that holds work rather than a \
                 question.",
                examples([labelled("modal", open_button("Open a window", Open::Modal))]),
            ),
            section(
                "Sheet",
                "Slides out of an edge and spans it. Which edge is the anchor; \
                 left and right run full height, top and bottom run full width.",
                examples([
                    labelled("left", open_button("From the left", Open::SheetLeft)),
                    labelled("bottom", open_button("From the bottom", Open::SheetBottom)),
                ]),
            ),
            section(
                "Bare layer",
                "No backdrop and no chrome — just a surface pinned to a corner \
                 of the viewport, above everything else.",
                examples([labelled("layer", open_button("Pin to a corner", Open::Corner))]),
            ),
            section(
                "Confirmed",
                "How many times the dialog's confirm button has been pressed.",
                text(format!("{}", self.confirmed)),
            ),
        ]
        .spacing(16);

        // Every layer reports a zero size, so it can sit at the end of a column
        // without shifting the page above it.
        column![page, self.surface()].boxed()
    }

    fn surface(&self) -> Element<'_, Message> {
        match self.open {
            None => iced::widget::space().width(0).height(0).boxed(),

            Some(Open::Dialog) => dialog(confirm_body(
                "Discard changes?",
                "This cannot be undone.",
            ))
            .open(true)
            .max_width(360.0)
            .on_dismiss(Message::Dismiss)
            .boxed(),

            Some(Open::Modal) => modal(
                column![
                    text(
                        "Drag the title bar to move this window, or its edges to \
                         resize it. The page underneath stays readable, which is \
                         the reason to use a modal rather than a dialog."
                    )
                    .size(13),
                    row![close_button("Close")].spacing(8),
                ]
                .spacing(16)
                .padding(4),
                "Modal window",
            )
            .open(true)
            .min_width(420.0)
            .min_height(240.0)
            .on_dismiss(Message::Dismiss)
            .boxed(),

            Some(Open::SheetLeft) => sheet(sheet_body(), Anchor::Left)
                .open(true)
                .min_width(280.0)
                .on_dismiss(Message::Dismiss)
                .boxed(),

            Some(Open::SheetBottom) => sheet(sheet_body(), Anchor::Bottom)
                .open(true)
                .min_height(200.0)
                .on_dismiss(Message::Dismiss)
                .boxed(),

            Some(Open::Corner) => layer(
                column![
                    text("A bare layer").size(15),
                    text("No backdrop, so the page behind stays live.").size(13),
                    close_button("Dismiss"),
                ]
                .spacing(10),
            )
            .open(true)
            .anchor(Anchor::BottomRight)
            .margin(24.0)
            .on_dismiss(Message::Dismiss)
            .boxed(),
        }
    }
}

fn open_button(label: &str, what: Open) -> Element<'_, Message> {
    button(text(label))
        .style(m3_button::tonal)
        .on_press(Message::Show(what))
        .boxed()
}

fn close_button(label: &str) -> Element<'_, Message> {
    button(text(label))
        .style(m3_button::text)
        .on_press(Message::Dismiss)
        .boxed()
}

fn confirm_body<'a>(title: &'a str, body: &'a str) -> Element<'a, Message> {
    column![
        text(title).size(20),
        text(body).size(13),
        row![
            iced::widget::space().width(Fill),
            close_button("Cancel"),
            button(text("Discard"))
                .style(m3_button::filled)
                .on_press(Message::Confirmed),
        ]
        .spacing(8),
    ]
    .spacing(16)
    .boxed()
}

fn sheet_body<'a>() -> Element<'a, Message> {
    container(
        column![
            text("Sheet").size(20),
            text(
                "Sheets span the edge they come from, so they are the natural \
                 place for navigation or a filter panel."
            )
            .size(13),
            close_button("Close"),
        ]
        .spacing(12),
    )
    .padding(24)
    .boxed()
}
