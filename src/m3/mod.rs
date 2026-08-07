//! Material Design 3 styles for the third-party widgets in this showcase.
//!
//! `material_theme` covers iced's own widgets, and `widgets::m3` covers one of
//! the custom ones (`color_picker_two`). Everything else needs a bridge, which
//! is what lives here. Each function follows the recipe from the `widgets::m3`
//! module docs:
//!
//! 1. `material_theme::scheme_for(theme)` resolves the active M3 scheme, with a
//!    fallback derived from iced's palette. That fallback is why the same
//!    function keeps working when the theme menu switches to `Theme::Nord`.
//! 2. Map each field to an M3 *role*, never a literal color.
//! 3. Take state layers, shape, and elevation from `material_theme::tokens`.

pub mod menu;
pub mod table;
pub mod tree;
