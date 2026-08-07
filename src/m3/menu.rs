//! Material Design 3 styling for [`widgets::menu`].
//!
//! `widgets::m3` only ships a style for `color_picker_two`, so the menu is
//! styled here instead — following the recipe in that module's docs, which is
//! also how a downstream crate would style any third-party widget:
//!
//! 1. [`scheme_for`] resolves the active M3 scheme, falling back to an
//!    approximation derived from iced's own palette. That fallback is what lets
//!    the very same style function keep working on `Theme::Nord` or
//!    `Theme::GruvboxDark` when the theme menu switches away from Material.
//! 2. Every field maps to an M3 *role* (`surface_container`, `on_surface`, …)
//!    rather than a literal color, so the menu tracks the seed and mode.
//! 3. State layers, shape, and elevation come from [`material_theme::tokens`],
//!    so hover and press match the built-in widgets exactly.

use iced::{Background, Border, Theme};

use material_theme::tokens::{disabled, elevation, shape, state};
use material_theme::{mix_alpha, scheme_for, with_alpha};

use widgets::menu::Style;

/// M3 styling for the menus in the title bar and the body.
pub fn material(theme: &Theme) -> Style {
    let s = scheme_for(theme);

    Style {
        // A menu panel floats above the app, so it sits one step up the
        // container scale from the surface it covers.
        background: Background::Color(s.surface_container),
        border: Border {
            color: s.outline_variant,
            width: 1.0,
            radius: shape::EXTRA_SMALL.into(),
        },
        shadow: elevation(&s, 2),

        text_color: s.on_surface,
        hovered_text_color: s.on_secondary_container,
        disabled_text_color: with_alpha(s.on_surface, disabled::CONTENT),

        hovered_item_background: Background::Color(s.secondary_container),
        item_radius: shape::EXTRA_SMALL,

        separator_color: s.outline_variant,

        // The trigger has to disappear into whatever is behind it — the title
        // bar, in this app — until it is pointed at.
        trigger_background: None,
        trigger_hovered_background: Background::Color(mix_alpha(
            s.surface_container_low,
            s.on_surface,
            state::HOVER,
        ))
        .into(),
        trigger_open_background: Background::Color(s.secondary_container).into(),

        trigger_text_color: s.on_surface_variant,
        trigger_active_text_color: s.on_secondary_container,
        trigger_radius: shape::EXTRA_SMALL,
    }
}
