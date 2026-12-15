//! `svg` and `image`.
//!
//! The SVG here is the app's own icon, which is also what the native frame
//! draws in the title bar — so restyling it here restyles that too.

use iced::Widget;
use iced::widget::{column, svg};
use iced::Element;

use material_theme::svg as m3_svg;

use crate::pages::Message;
use crate::ui::{examples, labelled, section};

const APP_ICON: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/app-icon.svg");

pub fn view() -> Element<'static, Message> {
    column![
        section(
            "SVG",
            "Vector art, rasterised at the size it is drawn — so it stays sharp \
             at any scale factor.",
            examples([
                labelled("24px", icon(24.0, m3_svg::on_surface_variant)),
                labelled("48px", icon(48.0, m3_svg::on_surface_variant)),
                labelled("96px", icon(96.0, m3_svg::on_surface_variant)),
            ]),
        ),
        section(
            "Recoloring",
            "An SVG style can replace every fill with one color. That is what \
             makes a single asset work across all 23 themes, rather than \
             needing a light and a dark copy.",
            examples([
                labelled("original", icon(56.0, m3_svg::original)),
                labelled("on_surface_variant", icon(56.0, m3_svg::on_surface_variant)),
                labelled("primary", icon(56.0, m3_svg::primary)),
                labelled("error", icon(56.0, m3_svg::error)),
            ]),
        ),
    ]
    .spacing(16)
    .boxed()
}

fn icon(
    size: f32,
    style: impl Fn(&iced::Theme, svg::Status) -> svg::Style + 'static,
) -> Element<'static, Message> {
    svg(svg::Handle::from_path(APP_ICON))
        .width(size)
        .height(size)
        .style(style)
        .boxed()
}
