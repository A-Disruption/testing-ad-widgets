//! Material Design 3 styling for [`advanced_table`].
//!
//! The table draws more rules than any other widget here — column, row, group,
//! frozen seam, gutter, header — and they only read as a hierarchy if their
//! weights differ. M3 gives exactly two outline roles, so the heavier rules use
//! `outline` and the hairlines use `outline_variant`.

use iced::{Background, Border, Theme};

use material_theme::tokens::{shape, state};
use material_theme::{mix_alpha, scheme_for, with_alpha};

use advanced_table::Style;

/// M3 styling for the table.
///
/// Striping is left to the caller: the demo page turns
/// `alternate_row_background` off from a toggle rather than swapping styles, so
/// only the one thing changes.
pub fn material(theme: &Theme) -> Style {
    let s = scheme_for(theme);

    Style {
        // The header is a raised container so it stays legible once the body
        // scrolls underneath it.
        header_background: Some(Background::Color(s.surface_container_high)),
        group_background: Some(Background::Color(s.surface_container_highest)),

        row_background: Some(Background::Color(s.surface)),
        alternate_row_background: Some(Background::Color(s.surface_container_low)),

        // Selection is a translucent primary wash rather than an opaque fill,
        // so the stripes and any per-cell coloring still show through.
        selected_row_background: Some(Background::Color(with_alpha(s.primary, 0.18))),
        selected_row_border: Some(s.primary),
        hovered_row_background: Some(Background::Color(mix_alpha(
            s.surface,
            s.on_surface,
            state::HOVER,
        ))),
        selected_column_background: Some(Background::Color(with_alpha(s.primary, 0.18))),
        selected_cell_background: Some(Background::Color(with_alpha(s.primary, 0.28))),
        selected_cell_border: Some(s.primary),

        border: Border {
            color: s.outline_variant,
            width: 1.0,
            radius: shape::EXTRA_SMALL.into(),
        },

        // Three weights: hairlines between columns and rows, `outline` for the
        // boundaries that separate things which move independently.
        column_divider: Some(s.outline_variant),
        row_divider: Some(s.outline_variant),
        group_divider: Some(s.outline),
        frozen_divider: Some(s.outline),
        gutter_divider: Some(s.outline_variant),
        header_divider: Some(s.outline),

        reorder_carry_background: Some(Background::Color(s.secondary_container)),
        reorder_indicator: Some(s.primary),

        header_text: Some(s.on_surface),
        group_text: Some(s.on_surface_variant),
        text: Some(s.on_surface),

        sort_indicator: Some(s.primary),
        sort_indicator_inactive: Some(with_alpha(s.on_surface_variant, 0.45)),
        sort_hovered_background: Some(Background::Color(mix_alpha(
            s.surface_container_high,
            s.on_surface,
            state::HOVER,
        ))),

        scrollbar_track: Some(Background::Color(s.surface_container_low)),
        scrollbar_thumb: Background::Color(s.outline_variant),
        scrollbar_thumb_hovered: Background::Color(s.outline),
        scrollbar_border: Border {
            radius: 4.0.into(),
            ..Border::default()
        },
    }
}

