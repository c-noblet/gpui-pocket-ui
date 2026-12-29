// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Bottom App Bar.
use gpui::{MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px, rgb};

use super::list_tile::ClickHandler;
use super::theme::MaterialTheme;

// ═══════════════════════════════════════════════════════════════════════════════
//  BottomAppBar
// ═══════════════════════════════════════════════════════════════════════════════

/// Internal icon entry for the bottom app bar.
struct BottomAppBarIcon {
    icon: String,
    on_click: ClickHandler,
    selected: bool,
}

/// A Material Design 3 **Bottom App Bar**.
///
/// A bottom app bar displays navigation and key actions at the bottom of
/// the screen. Unlike a [`NavigationBar`](super::navigation_bar::NavigationBarBuilder),
/// the bottom app bar focuses on actions (not destinations) and includes
/// an optional FAB.
///
/// # Layout
///
/// ```text
/// ┌────────────────────────────────────────────────────────────┐
/// │  🔍    📧    📸    🗑️                              ╭────╮ │
/// │                                                    │ ✏️  │ │
/// │                                                    ╰────╯ │
/// └────────────────────────────────────────────────────────────┘
/// ```
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::bottom_app_bar::BottomAppBar;
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// let bar = BottomAppBar::new(theme)
///     .icon("🔍", false, cx.listener(|this, _, _, cx| { /* search */ }))
///     .icon("📧", false, cx.listener(|this, _, _, cx| { /* mail */ }))
///     .icon("📸", false, cx.listener(|this, _, _, cx| { /* camera */ }))
///     .icon("🗑️", false, cx.listener(|this, _, _, cx| { /* delete */ }))
///     .fab("✏️", cx.listener(|this, _, _, cx| { /* compose */ }));
/// ```
pub struct BottomAppBar {
    theme: MaterialTheme,
    icons: Vec<BottomAppBarIcon>,
    fab_icon: Option<String>,
    fab_on_click: Option<ClickHandler>,
}

impl BottomAppBar {
    /// Create a new bottom app bar.
    pub fn new(theme: MaterialTheme) -> Self {
        Self {
            theme,
            icons: Vec::new(),
            fab_icon: None,
            fab_on_click: None,
        }
    }

    /// Add an action icon to the left side of the bar.
    ///
    /// # Parameters
    ///
    /// - `icon` — emoji or short icon string
    /// - `selected` — whether this icon is in a selected/active state
    /// - `on_click` — handler invoked when the icon is tapped
    pub fn icon(
        mut self,
        icon: impl Into<String>,
        selected: bool,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.icons.push(BottomAppBarIcon {
            icon: icon.into(),
            on_click: Box::new(on_click),
            selected,
        });
        self
    }

    /// Set the FAB (floating action button) displayed on the right side.
    ///
    /// The FAB is rendered as a regular-sized (56dp) rounded button inside
    /// the bar, following the MD3 bottom app bar spec.
    pub fn fab(
        mut self,
        icon: impl Into<String>,
        on_click: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.fab_icon = Some(icon.into());
        self.fab_on_click = Some(Box::new(on_click));
        self
    }
}

impl IntoElement for BottomAppBar {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        let t = self.theme;

        let mut bar = div()
            .id("bottom-app-bar")
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(px(80.0))
            .px(px(4.0))
            .bg(rgb(t.surface_container));

        // Icons (left side)
        let mut icons_row = div().flex().flex_row().items_center().flex_1();

        for (i, entry) in self.icons.into_iter().enumerate() {
            let fg = if entry.selected {
                t.on_surface
            } else {
                t.on_surface_variant
            };

            let icon_btn = div()
                .id(gpui::ElementId::Name(
                    format!("bottom-app-bar-icon-{i}").into(),
                ))
                .flex()
                .items_center()
                .justify_center()
                .size(px(48.0))
                .rounded_full()
                .cursor_pointer()
                .text_xl()
                .text_color(rgb(fg))
                .child(entry.icon)
                .on_mouse_down(MouseButton::Left, entry.on_click);

            icons_row = icons_row.child(icon_btn);
        }

        bar = bar.child(icons_row);

        // FAB (right side)
        if let Some(fab_icon) = self.fab_icon {
            let mut fab = div()
                .id("bottom-app-bar-fab")
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.0))
                .rounded(px(16.0))
                .bg(rgb(t.primary_container))
                .text_color(rgb(t.on_primary_container))
                .text_2xl()
                .cursor_pointer()
                .child(fab_icon);

            if let Some(handler) = self.fab_on_click {
                fab = fab.on_mouse_down(MouseButton::Left, handler);
            }

            bar = bar.child(div().pr(px(12.0)).child(fab));
        }

        bar.into_element()
    }
}
