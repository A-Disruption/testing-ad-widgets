//! Material Design 3 styling for [`widgets::tree`].

use iced::Theme;

use material_theme::tokens::{shape, state};
use material_theme::{scheme_for, with_alpha};

use widgets::tree::Style;

/// M3 styling for the tree.
///
/// `Tree` exposes `class` rather than `style`, so this is installed as
/// `.class(Box::new(m3::tree::material) as widgets::tree::StyleFn<'_, Theme>)`.
pub fn material(theme: &Theme) -> Style {
    let s = scheme_for(theme);

    Style {
        text: s.on_surface,

        selection_background: s.secondary_container,
        hover_background: with_alpha(s.on_surface, state::HOVER),
        row_radius: shape::SMALL,
        row_inset: 4.0,
        selection_text: s.on_secondary_container,
        selection_border: s.primary,
        focus_border: with_alpha(s.primary, 0.5),

        // The chevron is a control, the connector lines are structure — the
        // first should read, the second should recede.
        arrow_color: s.on_surface_variant,
        // Guides are translucent `on_surface_variant`, so they still show where
        // they cross a selected row; the focused branch's guide is the full role.
        line_color: with_alpha(s.on_surface_variant, 0.35),
        active_line_color: s.on_surface_variant,

        // Accept and deny have to be distinguishable at a glance mid-drag, so
        // they use the two roles M3 reserves for exactly that judgement.
        accept_drop_indicator_color: s.primary,
        deny_drop_indicator_color: s.error,
        // Pinned parent rows sit on the same surface as the tree.
        sticky_background: s.surface,
    }
}
