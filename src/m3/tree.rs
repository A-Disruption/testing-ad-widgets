//! Material Design 3 styling for [`widgets::tree`].

use iced::Theme;

use material_theme::{scheme_for, with_alpha};

use widgets::tree::Style;

/// M3 styling for the tree.
///
/// `TreeHandle` exposes `class` rather than `style`, so this is installed as
/// `.class(Box::new(m3::tree::material) as widgets::tree::StyleFn<'_, Theme>)`.
pub fn material(theme: &Theme) -> Style {
    let s = scheme_for(theme);

    Style {
        text: s.on_surface,

        selection_background: s.secondary_container,
        selection_text: s.on_secondary_container,
        selection_border: s.primary,
        focus_border: with_alpha(s.primary, 0.5),

        // The chevron is a control, the connector lines are structure — the
        // first should read, the second should recede.
        arrow_color: s.on_surface_variant,
        line_color: s.outline_variant,

        // Accept and deny have to be distinguishable at a glance mid-drag, so
        // they use the two roles M3 reserves for exactly that judgement.
        accept_drop_indicator_color: s.primary,
        deny_drop_indicator_color: s.error,
    }
}
