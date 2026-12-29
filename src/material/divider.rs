// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Divider.
use gpui::{Stateful, div, prelude::*, px, rgb};

use super::theme::MaterialTheme;

// ═══════════════════════════════════════════════════════════════════════════════
//  Divider
// ═══════════════════════════════════════════════════════════════════════════════

/// A Material Design 3 **Divider**.
///
/// A thin horizontal or vertical line used to separate content. MD3 defines
/// two divider types:
///
/// - **Full-width** — extends across the entire width of the container
/// - **Inset** — indented on the leading side (typically by 16dp)
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::divider::Divider;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// let full = Divider::new(theme);
/// let inset = Divider::new(theme).inset(16.0);
/// let vertical = Divider::new(theme).vertical();
/// ```
pub struct Divider {
    theme: MaterialTheme,
    /// Leading inset in logical pixels (0 = full-width).
    inset_start: f32,
    /// Trailing inset in logical pixels.
    inset_end: f32,
    /// Whether the divider is vertical instead of horizontal.
    is_vertical: bool,
    /// Thickness of the divider line (default 1dp).
    thickness: f32,
}

impl Divider {
    /// Create a new full-width horizontal divider.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            inset_start: 0.0,
            inset_end: 0.0,
            is_vertical: false,
            thickness: 1.0,
        }
    }

    /// Set a leading inset (left indent in LTR).
    pub fn inset(mut self, start: f32) -> Self {
        self.inset_start = start;
        self
    }

    /// Set both leading and trailing insets.
    pub fn insets(mut self, start: f32, end: f32) -> Self {
        self.inset_start = start;
        self.inset_end = end;
        self
    }

    /// Make the divider vertical instead of horizontal.
    pub fn vertical(mut self) -> Self {
        self.is_vertical = true;
        self
    }

    /// Override the thickness (default 1dp).
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    /// Create a middle-inset divider (indented on both sides by 16dp).
    pub fn middle(theme: MaterialTheme) -> Self {
        Self::new(theme).insets(16.0, 16.0)
    }

    /// Create a full-bleed horizontal divider with standard inset (16dp start).
    pub fn inset_standard(theme: MaterialTheme) -> Self {
        Self::new(theme).inset(16.0)
    }
}

impl IntoElement for Divider {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        let color = rgb(self.theme.outline_variant);

        if self.is_vertical {
            div()
                .id("divider-v")
                .w(px(self.thickness))
                .h_full()
                .mt(px(self.inset_start))
                .mb(px(self.inset_end))
                .bg(color)
                .into_element()
        } else {
            div()
                .id("divider-h")
                .w_full()
                .h(px(self.thickness))
                .ml(px(self.inset_start))
                .mr(px(self.inset_end))
                .bg(color)
                .into_element()
        }
    }
}
