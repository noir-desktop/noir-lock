//! Motion durations and the CSS they generate.
//!
//! A single place for the entry and exit fade lengths from the design
//! ("Motion" in `docs/noir-lock/DESIGN.md`), plus the reduced-motion case,
//! where both durations become zero.

/// Fade lengths in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Durations {
    /// Fade-in of the backdrop and the content on lock.
    pub entry_ms: u32,
    /// Fade-out after approval, before the session is released.
    pub exit_ms: u32,
}

/// Bezier curve shared by both fades.
pub const CURVE: &str = "cubic-bezier(0.16, 1, 0.3, 1)";

/// Returns the fade lengths. With reduced motion both are zero.
pub fn durations(animations_enabled: bool) -> Durations {
    if animations_enabled {
        Durations {
            entry_ms: 300,
            exit_ms: 200,
        }
    } else {
        Durations {
            entry_ms: 0,
            exit_ms: 0,
        }
    }
}

/// Builds the motion CSS for the given durations.
///
/// With zero durations the CSS carries no `transition`, so windows appear
/// and disappear at once.
pub fn motion_css(durations: Durations) -> String {
    let mut css = String::from(".noir-fade { opacity: 0; }\n");
    if durations.entry_ms == 0 && durations.exit_ms == 0 {
        css.push_str(".noir-fade.noir-visible { opacity: 1; }\n");
        css.push_str(".noir-fade.noir-leaving { opacity: 0; }\n");
    } else {
        css.push_str(&format!(
            ".noir-fade.noir-visible {{ opacity: 1; transition: opacity {}ms {}; }}\n",
            durations.entry_ms, CURVE
        ));
        css.push_str(&format!(
            ".noir-fade.noir-leaving {{ opacity: 0; transition: opacity {}ms {}; }}\n",
            durations.exit_ms, CURVE
        ));
    }
    css
}

/// Reads the desktop reduced-motion signal through GTK.
///
/// Returns false when `gtk-enable-animations` is off.
pub fn animations_enabled() -> bool {
    gtk4::Settings::default().is_some_and(|settings| settings.is_gtk_enable_animations())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_durations_match_the_design() {
        assert_eq!(
            durations(true),
            Durations {
                entry_ms: 300,
                exit_ms: 200,
            }
        );
    }

    #[test]
    fn reduced_motion_zeroes_both_durations() {
        assert_eq!(
            durations(false),
            Durations {
                entry_ms: 0,
                exit_ms: 0,
            }
        );
    }

    #[test]
    fn css_carries_both_transitions_when_enabled() {
        let css = motion_css(durations(true));
        assert!(
            css.contains("opacity 300ms cubic-bezier(0.16, 1, 0.3, 1)"),
            "entry transition missing: {css}"
        );
        assert!(
            css.contains("opacity 200ms cubic-bezier(0.16, 1, 0.3, 1)"),
            "exit transition missing: {css}"
        );
    }

    #[test]
    fn css_has_no_transition_with_reduced_motion() {
        let css = motion_css(durations(false));
        assert!(
            !css.contains("transition"),
            "reduced-motion CSS must not animate: {css}"
        );
    }
}
