//! `widgets::popover`.

use iced::Widget;
use iced::widget::{button, column, container, row, space, text};
use iced::{Element, Fill, Task};

use widgets::anchor::{Align, Side};
use widgets::popover::{hover_popover, popover};

use material_theme::button as m3_button;
use material_theme::container as m3_container;

use crate::ui::section;

#[derive(Debug, Clone)]
pub enum Message {
    Toggled(&'static str, bool),
    Chose(&'static str),
}

#[derive(Debug, Default)]
pub struct State {
    open: Option<&'static str>,
    last: Option<&'static str>,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Toggled(name, true) => self.open = Some(name),
            Message::Toggled(name, false) => {
                if self.open == Some(name) {
                    self.open = None;
                }
            }
            Message::Chose(label) => self.last = Some(label),
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "Click to open",
                "Unlike a tooltip, the content is interactive — the cursor can \
                 travel into it and press things. Visibility is the app's, so \
                 two popovers never end up open at once unless you want them to.",
                bar(row![
                    self.click_popover("click-a", "Open", Side::Bottom, Align::Start),
                    self.click_popover("click-b", "Aligned end", Side::Bottom, Align::End),
                    self.click_popover("click-c", "To the right", Side::Right, Align::Start),
                ]
                .spacing(8)),
            ),
            section(
                "Hover to open",
                "The interactive tooltip. A safe corridor keeps it open while \
                 the pointer crosses the gap between the trigger and the panel, \
                 which is what a plain tooltip cannot do.",
                bar(row![
                    hover_popover(
                        chip("Hover me"),
                        panel(
                            "Move the pointer down into this panel — it stays \
                             open, and the button below works.",
                            Message::Chose("hover panel"),
                        ),
                    )
                    .side(Side::Bottom)
                    .gap(8.0)
                    .max_width(260.0),
                    hover_popover(
                        chip("No corridor"),
                        panel(
                            "With the corridor off, leaving the trigger closes \
                             it immediately.",
                            Message::Chose("no corridor"),
                        ),
                    )
                    .side(Side::Bottom)
                    .gap(8.0)
                    .max_width(260.0)
                    .safe_corridor(false),
                ]
                .spacing(8)),
            ),
            section(
                "Dismissal",
                "By default a press outside closes it. Turning that off leaves \
                 the popover under the app's control entirely.",
                bar(row![
                    self.click_popover("sticky", "Stays until re-pressed", Side::Bottom, Align::Start),
                ]),
            ),
            section(
                "Result",
                "What the panels above reported.",
                text(self.last.unwrap_or("—")),
            ),
        ]
        .spacing(16)
        .boxed()
    }

    fn click_popover(
        &self,
        id: &'static str,
        label: &'static str,
        side: Side,
        align: Align,
    ) -> Element<'_, Message> {
        popover(
            chip(label),
            panel(
                "A popover holds real widgets, not just a label.",
                Message::Chose(label),
            ),
        )
        .open(self.open == Some(id))
        .on_toggle(move |open| Message::Toggled(id, open))
        .side(side)
        .align(align)
        .gap(8.0)
        .max_width(280.0)
        .dismiss_on_outside_press(id != "sticky")
        .boxed()
    }
}

fn bar<'a>(content: impl Widget<Message> + 'a) -> Element<'a, Message> {
    container(column![container(content.boxed()).width(Fill), space().height(180)])
        .padding(8)
        .width(Fill)
        .style(m3_container::filled_card)
        .boxed()
}

fn chip(label: &str) -> Element<'_, Message> {
    container(text(label).size(13))
        .padding([6, 12])
        .style(m3_container::outlined_card)
        .boxed()
}

fn panel(body: &str, message: Message) -> Element<'_, Message> {
    column![
        text(body).size(13),
        button(text("Press me").size(13))
            .style(m3_button::filled)
            .on_press(message),
    ]
    .spacing(10)
    .boxed()
}
