//! `container`, `scrollable`, `rule`, `space`, and `tooltip`.

use iced::Widget;
use iced::widget::{column, container, row, rule, scrollable, space, text, tooltip};
use iced::{Element, Fill, Task};

use material_theme::container as m3_container;
use material_theme::{rule as m3_rule, scrollable as m3_scrollable};

use crate::ui::{examples, labelled, section};

#[derive(Debug, Clone)]
pub enum Message {
    Scrolled(scrollable::Viewport),
}

#[derive(Debug, Default)]
pub struct State {
    offset: f32,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Scrolled(viewport) => self.offset = viewport.absolute_offset().y,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "Container styles",
                "M3's three card treatments. They differ in how much they lift \
                 off the surface, not in what they hold.",
                examples([
                    labelled("filled_card", card("Filled", m3_container::filled_card)),
                    labelled("elevated_card", card("Elevated", m3_container::elevated_card)),
                    labelled("outlined_card", card("Outlined", m3_container::outlined_card)),
                    labelled("surface", card("Surface", m3_container::surface)),
                ]),
            ),
            section(
                "Rule",
                "A divider. Horizontal and vertical, both styled from the M3 \
                 outline role so they stay visible on every theme.",
                column![
                    text("above"),
                    rule::horizontal(1).style(m3_rule::divider),
                    text("below"),
                    row![
                        text("left"),
                        rule::vertical(1).style(m3_rule::divider),
                        text("right"),
                    ]
                    .spacing(12)
                    .height(40),
                ]
                .spacing(10),
            ),
            section(
                "Space",
                "Deliberate emptiness. A `space` that fills is how you push \
                 things apart — the title bar's caption menus use one.",
                container(
                    row![text("pinned left"), space().width(Fill), text("pinned right")]
                        .width(Fill),
                )
                .padding(12)
                .style(m3_container::filled_card),
            ),
            section(
                "Scrollable",
                format!(
                    "Its own scrolling region, reporting its offset. Currently at {:.0}px.",
                    self.offset
                ),
                container(
                    scrollable(
                        column((1..=24).map(|line| {
                            text(format!("line {line} — scroll to see the rest")).boxed()
                        }))
                        .spacing(6)
                        .padding(12),
                    )
                    .on_scroll(|scroll| Message::Scrolled(scroll.viewport))
                    .style(m3_scrollable::default)
                    .height(160),
                )
                .style(m3_container::outlined_card),
            ),
            section(
                "Tooltip",
                "A label that appears on hover. Unlike the popover on its own \
                 page, it is not interactive — you cannot put a button in one.",
                examples([
                    labelled("top", hint("Hover me", "Above", tooltip::Position::Top)),
                    labelled("bottom", hint("Hover me", "Below", tooltip::Position::Bottom)),
                    labelled("left", hint("Hover me", "To the left", tooltip::Position::Left)),
                    labelled("right", hint("Hover me", "To the right", tooltip::Position::Right)),
                ]),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}

fn card<'a>(
    label: &'a str,
    style: impl Fn(&iced::Theme) -> container::Style + 'a,
) -> Element<'a, Message> {
    container(text(label))
        .padding(20)
        .width(120)
        .style(style)
        .boxed()
}

fn hint<'a>(
    label: &'a str,
    message: &'a str,
    position: tooltip::Position,
) -> Element<'a, Message> {
    tooltip(
        container(text(label)).padding([8, 14]).style(m3_container::filled_card),
        container(text(message).size(13))
            .padding([6, 10])
            .style(m3_container::elevated_card),
    )
    .position(position)
    .gap(6)
    .boxed()
}
