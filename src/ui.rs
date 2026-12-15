//! The showcase's own layout vocabulary.
//!
//! Every page is a stack of [`section`]s, and every section is a labelled card
//! holding one or more examples. Keeping that in one place is what makes the
//! pages comparable to each other rather than each being its own little design.

use iced::Widget;
use iced::widget::{column, container, row, text};
use iced::{Bottom, Center, Element, Fill, Padding, Shrink};

use material_theme::container as m3_container;
use material_theme::scheme_for;

/// A labelled card. The description is what the reader needs to know that the
/// example itself cannot show them.
pub fn section<'a, Message: 'a>(
    title: impl text::IntoFragment<'a>,
    description: impl text::IntoFragment<'a>,
    content: impl Widget<Message> + 'a,
) -> Element<'a, Message> {
    container(
        column![
            text(title).size(18),
            text(description)
                .size(13)
                .style(|theme: &iced::Theme| iced::widget::text::Style {
                    color: Some(scheme_for(theme).on_surface_variant),
                    selection: None,
                }),
            container(content.boxed()).padding(Padding::default().top(6)),
        ]
        .spacing(6),
    )
    .padding(20)
    .width(Fill)
    .style(m3_container::outlined_card)
    .boxed()
}

/// A row of examples that wraps rather than overflowing, so a page stays usable
/// when the window is narrow.
pub fn examples<'a, Message: 'a>(
    items: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    row(items)
        .spacing(12)
        .align_y(Bottom)
        .wrap()
        .vertical_spacing(16)
        .boxed()
}

/// One example with its name underneath, so a wrapped row of them stays
/// readable without a legend.
pub fn labelled<'a, Message: 'a>(
    label: impl text::IntoFragment<'a>,
    content: impl Widget<Message> + 'a,
) -> Element<'a, Message> {
    column![
        container(content.boxed()).align_x(Center),
        text(label)
            .size(11)
            .style(|theme: &iced::Theme| iced::widget::text::Style {
                color: Some(scheme_for(theme).on_surface_variant),
                selection: None,
            }),
    ]
    .spacing(6)
    .align_x(Center)
    .width(Shrink)
    .boxed()
}

/// The value a control currently holds, shown next to it. Several pages are
/// only interesting if you can see what you just changed.
pub fn readout<'a, Message: 'a>(value: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    container(text(value).size(13).font(iced::Font::MONOSPACE))
        .padding([4, 10])
        .style(m3_container::filled_card)
        .boxed()
}

/// A horizontal pair, vertically centred — a control and its readout.
pub fn with_readout<'a, Message: 'a>(
    control: impl Widget<Message> + 'a,
    value: impl text::IntoFragment<'a>,
) -> Element<'a, Message> {
    row![control.boxed(), readout(value)]
        .spacing(12)
        .align_y(Center)
        .boxed()
}
