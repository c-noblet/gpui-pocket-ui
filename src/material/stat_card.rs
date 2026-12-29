// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! A stat card: one figure, what it measures and how it moves.
//!
//! ```rust,ignore
//! StatCard::new("users", "Users", "1,200").trend("Up 12 %", Trend::Up);
//! ```
//!
//! A screen reader is given one node: the title, the value, the trend.
//!
//! Material 3 has no such component: it is a filled [`Card`], its text headline small and
//! label medium.
//!
//! <https://m3.material.io/components/cards/specs>

use std::rc::Rc;

use gpui::{App, ClickEvent, ElementId, Hsla, SharedString, Window, div, prelude::*, rems};

use super::card::Card;
use crate::pressable::OnClick;
use crate::theme::{Colors, Theme};

/// Size and line of the value, in rems so that they follow the text size.
const VALUE: (f32, f32) = (1.5, 2.0);
/// Size and line of the title and the trend.
const SMALL: (f32, f32) = (0.75, 1.0);

/// Which way a figure goes. The app's text has to say it too: the colour alone does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trend {
    /// Up, and that is good.
    Up,
    /// Down, and that is bad.
    Down,
    /// Neither.
    Steady,
}

impl Trend {
    fn color(self, colors: &Colors) -> Hsla {
        match self {
            Trend::Up => colors.primary,
            Trend::Down => colors.error,
            Trend::Steady => colors.on_surface_variant,
        }
    }
}

/// One figure on a card. It takes the width of its parent.
#[derive(IntoElement)]
pub struct StatCard {
    id: ElementId,
    title: SharedString,
    value: SharedString,
    trend: Option<(SharedString, Trend)>,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl StatCard {
    /// `title` says what `value` measures.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            value: value.into(),
            trend: None,
            disabled: false,
            on_click: None,
        }
    }

    /// How the figure moved, such as "Up 12 %".
    pub fn trend(mut self, text: impl Into<SharedString>, trend: Trend) -> Self {
        self.trend = Some((text.into(), trend));
        self
    }

    /// Greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes the whole card pressable. It runs on release, by touch, enter, space or a
    /// screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for StatCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let spoken: SharedString = match &self.trend {
            Some((trend, _)) => format!("{}, {}, {trend}", self.title, self.value).into(),
            None => format!("{}, {}", self.title, self.value).into(),
        };
        let line = |size: (f32, f32), color: Hsla, text: SharedString| {
            div()
                .text_size(rems(size.0))
                .line_height(rems(size.1))
                .text_color(color)
                .child(text)
        };
        let content = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(line(SMALL, colors.on_surface_variant, self.title))
            .child(line(VALUE, colors.on_surface, self.value))
            .children(
                self.trend
                    .map(|(text, trend)| line(SMALL, trend.color(&colors), text)),
            );

        let card = Card::new(self.id, spoken)
            .disabled(self.disabled)
            .child(content);
        match self.on_click {
            Some(on_click) => {
                card.on_click(move |event, pressed, app| on_click(event, pressed, app))
            }
            None => card,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::conformance;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext, px};

    struct Page(crate::test_support::Count);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.0.clone();
            div()
                .w(px(240.0))
                .child(StatCard::new("users", "Users", "1,200").trend("Up 12 %", Trend::Up))
                .child(
                    StatCard::new("orders", "Orders", "328").on_click(move |_, _, _| clicks.add()),
                )
        }
    }

    #[gpui::test]
    fn it_is_read_at_once_and_pressed_when_asked(cx: &mut TestAppContext) {
        let clicks = crate::test_support::Count::default();
        let seen = clicks.clone();
        let (_, cx) = open(cx, |_, _| Page(clicks));
        let small = cx.debug_bounds("users").unwrap();

        let nodes = tree(cx);
        assert_eq!(
            conformance::node(&nodes, "Users, 1,200, Up 12 %")["role"],
            "Group"
        );
        assert_eq!(conformance::node(&nodes, "Orders, 328")["role"], "Button");
        crate::test_support::tap(cx, "orders");
        crate::test_support::press(cx, "tab");
        crate::test_support::press(cx, "enter");
        assert_eq!(seen.get(), 2);
        assert!(cx.debug_bounds("orders").unwrap().size.height >= px(48.0));

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("users").unwrap();
        assert!(large.right() <= px(240.0), "{large:?}");
        assert!(large.size.height > small.size.height, "{small:?} {large:?}");
    }
}
