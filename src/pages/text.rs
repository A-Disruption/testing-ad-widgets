//! `iced::widget::text` — the one widget every other page is built out of.

use iced::Widget;
use iced::widget::{column, rich_text, span, text};
use iced::{Center, Element, Fill, Font, Right};

use material_theme::scheme_for;

use crate::pages::Message;
use crate::ui::{examples, labelled, section};

pub fn view() -> Element<'static, Message> {
    column![
        section(
            "Scale",
            "Sizes are logical pixels, so they track the window's scale factor \
             rather than the physical display.",
            column![
                text("Display 45").size(45),
                text("Headline 32").size(32),
                text("Title 22").size(22),
                text("Body 16").size(16),
                text("Label 12").size(12),
            ]
            .spacing(4),
        ),
        section(
            "Fonts",
            "The default font, the monospace family, and the Lucide icon font \
             the custom widgets draw their glyphs from.",
            examples([
                labelled("default", text("The quick brown fox")),
                labelled("monospace", text("The quick brown fox").font(Font::MONOSPACE)),
                labelled(
                    "lucide",
                    text(widgets::lucide::Icon::Settings.character())
                        .font(widgets::lucide::FONT)
                        .size(20),
                ),
            ]),
        ),
        section(
            "Weight and style",
            "A `Font` carries weight, stretch and style, so these are all the \
             same family.",
            examples([
                labelled("light", text("Weight").font(weight(iced::font::Weight::Light))),
                labelled("normal", text("Weight")),
                labelled("semibold", text("Weight").font(weight(iced::font::Weight::Semibold))),
                labelled("bold", text("Weight").font(weight(iced::font::Weight::Bold))),
                labelled("italic", text("Style").font(italic())),
            ]),
        ),
        section(
            "Color",
            "Colors come from the theme's M3 roles, which is what lets the \
             whole showcase repaint from the cog menu.",
            examples([
                labelled("on_surface", role("Primary text", |s| s.on_surface)),
                labelled("on_surface_variant", role("Secondary text", |s| s.on_surface_variant)),
                labelled("primary", role("Accent", |s| s.primary)),
                labelled("error", role("Error", |s| s.error)),
            ]),
        ),
        section(
            "Alignment",
            "Alignment only does anything once the text has more width than it \
             needs, so these are all stretched to fill.",
            column![
                text("Left").width(Fill),
                text("Centered").width(Fill).align_x(Center),
                text("Right").width(Fill).align_x(Right),
            ]
            .spacing(4),
        ),
        section(
            "Rich text",
            "`rich_text` composes spans with their own size, color, and font \
             into a single shaped paragraph.",
            rich_paragraph(),
        ),
    ]
    .spacing(16)
    .boxed()
}

/// The spans need a `Link` type, and nothing here is a link — so it is `()`,
/// which the annotation on the vector is what pins down.
fn rich_paragraph() -> Element<'static, Message> {
    let spans: Vec<text::Span<'static, ()>> = vec![
        span("A paragraph can mix "),
        span("weights").font(weight(iced::font::Weight::Bold)),
        span(", "),
        span("sizes").size(22),
        span(", and "),
        span("color").color(iced::Color::from_rgb(0.85, 0.4, 0.4)),
        span(
            " without splitting into separate widgets — which is what keeps the \
             line breaks correct.",
        ),
    ];

    rich_text(spans).boxed()
}

fn weight(weight: iced::font::Weight) -> Font {
    Font {
        weight,
        ..Font::default()
    }
}

fn italic() -> Font {
    Font {
        style: iced::font::Style::Italic,
        ..Font::default()
    }
}

fn role(
    label: &'static str,
    pick: fn(&material_theme::MaterialScheme) -> iced::Color,
) -> Element<'static, Message> {
    text(label)
        .style(move |theme: &iced::Theme| text::Style {
            color: Some(pick(&scheme_for(theme))),
            selection: None,
        })
        .boxed()
}
