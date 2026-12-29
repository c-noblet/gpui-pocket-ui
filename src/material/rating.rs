// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! A rating in stars, chosen or only shown.
//!
//! ```rust,ignore
//! Rating::new("stars", "Your rating", |n| format!("{n} of 5 stars"))
//!     .value(self.stars)
//!     .on_change(cx.listener(|this, stars, _, cx| this.rate(*stars, cx)));
//! ```
//!
//! Material 3 has no specification for it. The stars are Material Symbols, drawn in the
//! primary colour, each in a 48 dp target.

use std::rc::Rc;

use gpui::accesskit::{Role, Toggled};
use gpui::{App, ElementId, SharedString, Window, div, prelude::*, px, rems};

use crate::icon::{STAR, STAR_FILLED, glyph};
use crate::pressable::{CONTAINER, OnClick, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Side of a star that is only shown.
const SMALL: f32 = 24.0;
/// Side of a star that is pressed.
const STAR_SIDE: f32 = 32.0;
/// Size and line of the label, in rems.
const TEXT: (f32, f32) = (0.875, 1.25);
/// How many stars unless the app says otherwise.
const MAX: u8 = 5;

/// Runs with the number of stars.
type OnChange = Rc<dyn Fn(&u8, &mut Window, &mut App)>;

/// Stars out of a number.
#[derive(IntoElement)]
pub struct Rating {
    id: SharedString,
    label: SharedString,
    spoken: Rc<dyn Fn(u8) -> SharedString>,
    value: u8,
    max: u8,
    read_only: bool,
    on_change: Option<OnChange>,
}

impl Rating {
    /// `label` names the rating and `spoken` says a number of stars, both to screen readers.
    /// The label is also shown. The star for `n` has the id `{id}-{n}`.
    pub fn new<S: Into<SharedString>>(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        spoken: impl Fn(u8) -> S + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            spoken: Rc::new(move |n| spoken(n).into()),
            value: 0,
            max: MAX,
            read_only: false,
            on_change: None,
        }
    }

    /// The stars given; 0 for none.
    pub fn value(mut self, value: u8) -> Self {
        self.value = value;
        self
    }

    /// Out of how many; 5 by default.
    pub fn max(mut self, max: u8) -> Self {
        self.max = max.max(1);
        self
    }

    /// Only shown: smaller, and one thing to a screen reader.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Runs on release with the number of the star. The app changes what is shown.
    pub fn on_change(mut self, on_change: impl Fn(&u8, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    fn star(&self, number: u8, colors: &Colors) -> impl IntoElement {
        let path = if number <= self.value {
            STAR_FILLED
        } else {
            STAR
        };
        let color = if number <= self.value {
            colors.primary
        } else {
            colors.on_surface_variant
        };
        let drawn = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(CONTAINER))
            .child(state_layer(colors.primary))
            .child(glyph(path.into(), color, Some(STAR_SIDE)));
        let on_click: Option<OnClick> = self.on_change.clone().map(|change| {
            Rc::new(move |_: &_, w: &mut Window, cx: &mut App| change(&number, w, cx)) as _
        });
        let state = if number == self.value {
            Toggled::True
        } else {
            Toggled::False
        };
        pressable(
            ElementId::Name(format!("{}-{number}", self.id).into()),
            Role::RadioButton,
            (self.spoken)(number),
            false,
            colors.primary,
            on_click,
        )
        .flex_none()
        .aria_toggled(state)
        .child(drawn)
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let selector = self.id.clone();
        let stars = div()
            .id(ElementId::Name(self.id.clone()))
            .debug_selector(move || selector.to_string())
            .flex()
            .flex_wrap();
        let stars = if self.read_only {
            let name = format!("{}, {}", self.label, (self.spoken)(self.value));
            stars
                .role(Role::Image)
                .aria_label(name)
                .children((1..=self.max).map(|number| {
                    let path = if number <= self.value {
                        STAR_FILLED
                    } else {
                        STAR
                    };
                    glyph(path.into(), colors.primary, Some(SMALL))
                }))
        } else {
            stars
                .role(Role::RadioGroup)
                .aria_label(self.label.clone())
                .children((1..=self.max).map(|number| self.star(number, &colors)))
        };
        div()
            .flex()
            .flex_col()
            .items_start()
            .flex_none()
            .max_w_full()
            .child(
                div()
                    .text_size(rems(TEXT.0))
                    .line_height(rems(TEXT.1))
                    .text_color(colors.on_surface)
                    .child(self.label),
            )
            .child(stars)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::material::conformance::node;
    use crate::test_support::{open, press, swipe, tap, tree};

    struct Page(u8);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .child(
                    Rating::new("stars", "Your rating", |n| format!("{n} stars"))
                        .value(self.0)
                        .on_change(cx.listener(|page, n, _, cx| {
                            page.0 = *n;
                            cx.notify();
                        })),
                )
                .child(
                    Rating::new("average", "Average", |n| format!("{n} stars"))
                        .value(4)
                        .read_only(true),
                )
        }
    }

    #[gpui::test]
    fn a_star_is_a_choice_among_the_others(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, |_, _| Page(0));
        let size = cx.debug_bounds("stars-5").unwrap().size;
        assert!(size.width >= px(48.0) && size.height >= px(48.0));
        let at = cx.debug_bounds("stars-3").unwrap().center();
        swipe(cx, at, px(-90.0));
        swipe(cx, at, px(90.0));
        assert_eq!(page.read_with(cx, |page, _| page.0), 0);

        tap(cx, "stars-3");
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |page, _| page.0), 3);
        press(cx, "tab");
        press(cx, "enter");
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |page, _| page.0), 1);

        let nodes = tree(cx);
        assert_eq!(node(&nodes, "Your rating")["role"], "RadioGroup");
        assert_eq!(node(&nodes, "1 stars")["toggled"], "True");
        assert_eq!(node(&nodes, "3 stars")["toggled"], "False");
        assert_eq!(node(&nodes, "Average, 4 stars")["role"], "Image");
    }
}
