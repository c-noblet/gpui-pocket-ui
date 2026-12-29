// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Badge.
use gpui::{Stateful, div, prelude::*, px, rgb};

use super::theme::MaterialTheme;

// ═══════════════════════════════════════════════════════════════════════════════
//  Badge
// ═══════════════════════════════════════════════════════════════════════════════

/// The visual type of a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeType {
    /// A small dot indicator (no text) — 6×6dp.
    #[default]
    Dot,
    /// A larger pill with text content — 16dp tall, variable width.
    Label,
}

/// A Material Design 3 **Badge**.
///
/// A small status indicator that appears on or near an icon, avatar, or
/// other element. Badges come in two forms:
///
/// - **Dot** — a small 6×6dp circle indicating new content or status
/// - **Label** — a pill-shaped badge with text (e.g. "3", "99+", "New")
///
/// Badges use the `error` color by default for high visibility.
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::badge::Badge;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// let dot = Badge::dot(theme);
/// let count = Badge::label("3", theme);
/// let large = Badge::label("99+", theme);
/// ```
pub struct Badge {
    theme: MaterialTheme,
    badge_type: BadgeType,
    text: Option<String>,
    /// Custom background colour override (None = use error).
    bg_override: Option<u32>,
    /// Custom text colour override (None = use on_error).
    fg_override: Option<u32>,
}

impl Badge {
    /// Create a **dot** badge (no text).
    pub fn dot(theme: MaterialTheme) -> Self {
        Self {
            theme,
            badge_type: BadgeType::Dot,
            text: None,
            bg_override: None,
            fg_override: None,
        }
    }

    /// Create a **label** badge with text content.
    pub fn label(text: impl Into<String>, theme: MaterialTheme) -> Self {
        Self {
            theme,
            badge_type: BadgeType::Label,
            text: Some(text.into()),
            bg_override: None,
            fg_override: None,
        }
    }

    /// Override the background colour.
    pub fn bg(mut self, color: u32) -> Self {
        self.bg_override = Some(color);
        self
    }

    /// Override the text colour (label badges only).
    pub fn fg(mut self, color: u32) -> Self {
        self.fg_override = Some(color);
        self
    }
}

impl IntoElement for Badge {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        let t = self.theme;
        let bg_color = self.bg_override.unwrap_or(t.error);
        let fg_color = self.fg_override.unwrap_or(t.on_error);

        match self.badge_type {
            BadgeType::Dot => div()
                .id("badge-dot")
                .size(px(6.0))
                .rounded_full()
                .bg(rgb(bg_color))
                .into_element(),

            BadgeType::Label => {
                let text = self.text.unwrap_or_default();
                let single_char = text.len() <= 1;

                let mut badge = div()
                    .id("badge-label")
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(16.0))
                    .rounded_full()
                    .bg(rgb(bg_color))
                    .text_color(rgb(fg_color))
                    .text_size(px(11.0))
                    .line_height(px(16.0));

                if single_char {
                    badge = badge.min_w(px(16.0));
                } else {
                    badge = badge.min_w(px(16.0)).px(px(4.0));
                }

                badge.child(text).into_element()
            }
        }
    }
}
