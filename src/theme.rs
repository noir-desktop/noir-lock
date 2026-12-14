//! Lock stylesheet rendered from noir-ui design tokens.
//!
//! `style.css` is a template with `{{name}}` placeholders, the same syntax
//! as `noir-launcher` `render_css` (plain `.replace`, no other engine).
//! `render_default_css` fills it from the dark `noir-ui` palette, so the
//! installed CSS never drifts from the tokens.

use noir_ui::tokens::dark;

/// Palette values used by the lock stylesheet.
pub struct Palette {
    pub surface_base: &'static str,
    pub surface_elevated: &'static str,
    pub surface_border: &'static str,
    pub text_primary: &'static str,
    pub text_muted: &'static str,
    pub text_faint: &'static str,
    pub accent_primary: &'static str,
    pub accent_error: &'static str,
    /// `surface_base` as `r, g, b` for the `rgba` dim layer.
    pub surface_base_rgb: String,
}

/// The dark `noir-ui` palette, with the base surface also as `r, g, b`.
pub fn dark_palette() -> Palette {
    Palette {
        surface_base: dark::SURFACE_BASE,
        surface_elevated: dark::SURFACE_ELEVATED,
        surface_border: dark::SURFACE_BORDER,
        text_primary: dark::TEXT_PRIMARY,
        text_muted: dark::TEXT_MUTED,
        text_faint: dark::TEXT_FAINT,
        accent_primary: dark::ACCENT_PRIMARY,
        accent_error: dark::ACCENT_ERROR,
        surface_base_rgb: hex_to_rgb(dark::SURFACE_BASE),
    }
}

fn hex_to_rgb(hex: &str) -> String {
    let hex = hex.trim_start_matches('#');
    let channel = |i: usize| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap_or(0);
    format!("{}, {}, {}", channel(0), channel(1), channel(2))
}

/// Fills the `{{name}}` placeholders of the lock stylesheet template.
pub fn render_css(template: &str, palette: &Palette) -> String {
    template
        .replace("{{surface_base}}", palette.surface_base)
        .replace("{{surface_elevated}}", palette.surface_elevated)
        .replace("{{surface_border}}", palette.surface_border)
        .replace("{{text_primary}}", palette.text_primary)
        .replace("{{text_muted}}", palette.text_muted)
        .replace("{{text_faint}}", palette.text_faint)
        .replace("{{accent_primary}}", palette.accent_primary)
        .replace("{{accent_error}}", palette.accent_error)
        .replace("{{surface_base_rgb}}", &palette.surface_base_rgb)
}

/// Renders the bundled stylesheet with the dark token palette.
pub fn render_default_css() -> String {
    render_css(include_str!("style.css"), &dark_palette())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_default_css_matches_the_saved_stylesheet() {
        let expected = include_str!("../tests/fixtures/style.css").to_uppercase();
        assert_eq!(render_default_css().to_uppercase(), expected);
    }

    #[test]
    fn dark_palette_comes_from_the_tokens() {
        let palette = dark_palette();
        assert_eq!(palette.surface_base, dark::SURFACE_BASE);
        assert_eq!(palette.accent_primary, dark::ACCENT_PRIMARY);
        assert_eq!(palette.surface_base_rgb, "11, 11, 12");
    }
}
