// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! A page that scrolls up and down, and keeps the text field that is typed in on screen
//! when the keyboard comes up.
//!
//! It fills what its parent, a flex column, leaves. Keep that parent clear of the keyboard:
//! pad it with `window.insets().ime.bottom`. Android gives that inset on every version,
//! below Android 11 when the activity has `windowSoftInputMode="adjustResize"`; iOS gives
//! none.
//!
//! ```rust,ignore
//! ScrollPage::new("settings").child(name_field).child(email_field)
//! ```

#![expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]

use gpui::{
    AnyElement, App, Bounds, ElementId, ParentElement, Pixels, RenderOnce, ScrollHandle, Window,
    canvas, div, point, prelude::*, px,
};

/// A page that scrolls. See the [module](self).
#[derive(IntoElement)]
pub struct ScrollPage {
    id: ElementId,
    scroll: Option<ScrollHandle>,
    children: Vec<AnyElement>,
}

impl ScrollPage {
    /// An empty page. Its place is kept as long as `id` is drawn.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            scroll: None,
            children: Vec::new(),
        }
    }

    /// Scroll with `handle`, for an app that reads or sets the place itself.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}

impl ParentElement for ScrollPage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = self.scroll.unwrap_or_else(|| {
            window
                .use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let page = div()
            .id(self.id)
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(self.children);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(page)
            .child(answer_autoscroll(scroll, px(0.0)))
    }
}

/// Scrolls `scroll` to what a text field in it asks to see. Put it after the scrolling
/// element, which gpui does not answer for on its own. Up to `spare` of the room asked
/// above and below the field is given up when the whole does not fit.
pub(crate) fn answer_autoscroll(scroll: ScrollHandle, spare: Pixels) -> impl IntoElement {
    // Prepainted after the page, once a field in it has asked.
    canvas(
        move |_, drawn, app| {
            let Some(asked) = drawn.take_autoscroll() else {
                return;
            };
            if !content(&scroll).contains(&asked.center()) {
                // From elsewhere on the screen: for a page around this one.
                drawn.request_autoscroll(asked);
                return;
            }
            let over = (asked.size.height - scroll.bounds().size.height) / 2.0;
            let wanted = asked.dilate(-over.max(px(0.0)).min(spare));
            if show(&scroll, wanted) {
                // The page has been laid out: the next frame shows it moved.
                drawn.defer(app, |later, _| later.refresh());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// Where the whole page is, what is scrolled out included.
fn content(scroll: &ScrollHandle) -> Bounds<Pixels> {
    let view = scroll.bounds();
    let mut size = view.size;
    size.height += scroll.max_offset().y;
    Bounds::new(view.origin + scroll.offset(), size)
}

/// Scroll as little as needed to show `asked`; its top wins when it does not fit.
/// Whether anything moved.
fn show(scroll: &ScrollHandle, asked: Bounds<Pixels>) -> bool {
    let view = scroll.bounds();
    let offset = scroll.offset();
    let by = if asked.top() < view.top() || asked.size.height > view.size.height {
        view.top() - asked.top()
    } else {
        (view.bottom() - asked.bottom()).min(px(0.0))
    };
    let y = (offset.y + by).clamp(-scroll.max_offset().y, px(0.0));
    if y == offset.y {
        return false;
    }
    scroll.set_offset(point(offset.x, y));
    true
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Entity, Render, TestAppContext};

    use super::*;
    use crate::material::TextField;
    use crate::test_support::open;

    struct Screen {
        height: f32,
        field: Entity<TextField>,
    }

    impl Render for Screen {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(300.0))
                .h(px(self.height))
                .child(
                    ScrollPage::new("page")
                        .child(div().h(px(400.0)))
                        .child(self.field.clone())
                        .child(div().h(px(400.0))),
                )
        }
    }

    #[gpui::test]
    fn a_keyboard_that_comes_up_leaves_the_field_on_screen(cx: &mut TestAppContext) {
        let (screen, cx) = open(cx, |_, cx| Screen {
            height: 600.0,
            field: cx.new(|cx| TextField::new("field", "Name", cx)),
        });
        let before = cx.debug_bounds("field").unwrap();
        let field = screen.read_with(cx, |screen, _| screen.field.clone());
        cx.update(|window, cx| field.update(cx, |field, cx| field.focus(window, cx)));
        cx.run_until_parked();
        // It was on screen: nothing moves.
        assert_eq!(cx.debug_bounds("field").unwrap(), before);

        screen.update(cx, |screen, cx| {
            screen.height = 300.0;
            cx.notify();
        });
        cx.run_until_parked();

        let after = cx.debug_bounds("field").unwrap();
        assert!(
            after.bottom() <= px(300.0) && after.top() >= px(0.0),
            "{after:?}"
        );
    }
}
