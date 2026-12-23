//! Lock stylesheet rendered from noir-ui design tokens.
//!
//! `style.css` is a template with `{{name}}` placeholders, filled by the
//! shared `noir_ui::css` renderer. `render_default_css` prepends the shared
//! frame primitives and fills both from the dark `noir-ui` palette, so the
//! installed CSS never drifts from the tokens.

use noir_ui::css::{primitives, render, Variant};

/// Renders the bundled stylesheet with the dark token palette.
pub fn render_default_css() -> String {
    format!(
        "{}\n{}",
        primitives(Variant::Dark),
        render(include_str!("style.css"), Variant::Dark, &[])
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use noir_ui::tokens::dark;

    #[test]
    fn rendered_default_css_matches_the_saved_stylesheet() {
        let expected = include_str!("../tests/fixtures/style.css").to_uppercase();
        assert_eq!(render_default_css().to_uppercase(), expected);
    }

    #[test]
    fn rendered_css_comes_from_the_tokens() {
        let css = render_default_css();
        for color in [
            dark::SURFACE_BASE,
            dark::SURFACE_ELEVATED,
            dark::SURFACE_BORDER,
            dark::SURFACE_OUTLINE,
            dark::TEXT_PRIMARY,
            dark::TEXT_MUTED,
            dark::ACCENT_PRIMARY,
            dark::ACCENT_ERROR,
        ] {
            assert!(css.contains(color), "missing token color {color}");
        }
        assert!(css.contains("11, 11, 12"));
    }
}
