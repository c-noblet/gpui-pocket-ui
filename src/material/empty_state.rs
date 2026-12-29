//! What a screen shows when it has nothing to show, or could not load it.
//!
//! ```rust,ignore
//! EmptyState::new("inbox", "No messages").icon(MAIL).body("New messages show up here.");
//! EmptyState::new("failed", "Could not load the trips")
//!     .error()
//!     .body("Check the connection.")
//!     .action(Button::new("retry", "Retry"));
//! ```
//!
//! Material 3 has no specification for empty states: a 48 dp icon, a title and body text in
//! the middle, with at most one action under them, are choices of this crate.

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, ElementId, FontWeight, SharedString, Window, div, prelude::*, px, rems,
};

use crate::icon::glyph;
use crate::theme::Theme;

/// Side of the icon.
const ICON: f32 = 48.0;
/// Padding around everything.
const PADDING: f32 = 24.0;
/// Room between two parts.
const GAP: f32 = 8.0;
/// Title size and line, in rems so that they follow the text size.
const TITLE: (f32, f32) = (1.0, 1.5);
/// Body size and line.
const BODY: (f32, f32) = (0.875, 1.25);

/// A title, and why there is nothing, in the middle of its room.
#[derive(IntoElement)]
pub struct EmptyState {
    id: ElementId,
    title: SharedString,
    body: Option<SharedString>,
    icon: Option<SharedString>,
    action: Option<AnyElement>,
    error: bool,
}

impl EmptyState {
    /// `title` says what is missing.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: None,
            icon: None,
            action: None,
            error: false,
        }
    }

    /// More about it.
    pub fn body(mut self, text: impl Into<SharedString>) -> Self {
        self.body = Some(text.into());
        self
    }

    /// An SVG drawn over the title. It is not spoken.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// What the user can do about it, usually a button.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Something went wrong: the icon takes the error colour and a screen reader is
    /// given an alert.
    pub fn error(mut self) -> Self {
        self.error = true;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (role, tint) = if self.error {
            (Role::Alert, colors.error)
        } else {
            (Role::Group, colors.on_surface_variant)
        };
        let spoken: SharedString = match self.body.as_ref() {
            Some(body) => format!("{}. {body}", self.title).into(),
            None => self.title.clone(),
        };
        let selector = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(role)
            .aria_label(spoken)
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .min_w_0()
            .p(px(PADDING))
            .text_center()
            .children(self.icon.map(|path| glyph(path, tint, Some(ICON))))
            .child(
                div()
                    .max_w_full()
                    .text_size(rems(TITLE.0))
                    .line_height(rems(TITLE.1))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.on_surface)
                    .child(self.title),
            )
            .children(self.body.map(|body| {
                div()
                    .max_w_full()
                    .text_size(rems(BODY.0))
                    .line_height(rems(BODY.1))
                    .text_color(colors.on_surface_variant)
                    .child(body)
            }))
            .children(self.action)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::material::button::Button;
    use crate::material::conformance;
    use crate::test_support::{Count, open, touch_tap, tree};

    const LONG: &str = "Impossible de charger les voyages enregistrés sur ce téléphone";

    struct Page(Count);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let retried = self.0.clone();
            div().w(px(240.0)).child(
                EmptyState::new("state", LONG)
                    .error()
                    .body(LONG)
                    .icon(crate::icon::CLOSE)
                    .action(Button::new("retry", "Retry").on_click(move |_, _, _| retried.add())),
            )
        }
    }

    #[gpui::test]
    fn it_is_an_alert_with_an_action_that_grows_with_the_text(cx: &mut TestAppContext) {
        let retried = Count::default();
        let (_, cx) = open(cx, |_, _| Page(retried.clone()));
        touch_tap(cx, "retry");
        assert_eq!(retried.get(), 1);
        let nodes = tree(cx);
        assert_eq!(
            conformance::node(&nodes, &format!("{LONG}. {LONG}"))["role"],
            "Alert"
        );

        let small = cx.debug_bounds("state").unwrap();
        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("state").unwrap();
        assert!(large.right() <= px(240.0), "{large:?}");
        assert!(large.size.height > small.size.height, "{small:?} {large:?}");
    }
}
