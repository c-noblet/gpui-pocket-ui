// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 card: content about one subject, filled, elevated or outlined.
//!
//! ```rust,ignore
//! Card::new("trip", "Trip to Lyon")
//!     .variant(CardVariant::Outlined)
//!     .title("Trip to Lyon")
//!     .body("Two nights.")
//!     .child(Button::new("book", "Book"));
//! // Pressed as a whole. Such a card holds no control.
//! Card::new("open-trip", "Open the trip to Lyon").title("Trip to Lyon").on_click(open);
//! // A banner is a card with text buttons.
//! Card::new("offline", "No connection")
//!     .body("No connection. Changes are kept on this phone.")
//!     .child(Button::new("retry", "Retry").variant(Variant::Text));
//! ```
//!
//! [`Card::fill`] replaces the fill of any variant; the outline and the shadow stay.
//! White rows in a white card: give the card and the list the same role,
//! `surface_container_lowest`, with [`Card::fill`] and `SwipeRow::fill`.
//!
//! [`Card::padding`] and [`Card::gap`] change the room inside and between parts; with
//! both at 0, rows fill the card and touch.
//!
//! <https://m3.material.io/components/cards/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`FilledCardTokens`], [`ElevatedCardTokens`] and [`OutlinedCardTokens`]. The padding
//! and the text are not part of them: 16 dp, title medium and body medium.
//!
//! [`FilledCardTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/FilledCardTokens.kt
//! [`ElevatedCardTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ElevatedCardTokens.kt
//! [`OutlinedCardTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/OutlinedCardTokens.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, SharedString, Window, div,
    prelude::*, px, rems,
};

use crate::a11y::{self, Flag, flag};
use crate::pressable::{OnClick, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Padding inside.
const PADDING: f32 = 16.0;
/// Room between two parts.
const GAP: f32 = 8.0;
/// Width of the outline.
const OUTLINE: f32 = 1.0;
/// Title size and line, in rems so that they follow the text size.
const TITLE: (f32, f32) = (1.0, 1.5);
/// Body size and line.
const BODY: (f32, f32) = (0.875, 1.25);
/// Opacity of a disabled card.
const DISABLED: f32 = 0.38;

/// How a card stands out from the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CardVariant {
    /// A tinted fill.
    #[default]
    Filled,
    /// A lighter fill with a shadow.
    Elevated,
    /// An outline.
    Outlined,
}

enum Part {
    Title(SharedString),
    Body(SharedString),
    Child(AnyElement),
}

/// Content about one subject. It takes the width of its parent.
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    label: SharedString,
    variant: CardVariant,
    parts: Vec<Part>,
    disabled: bool,
    on_click: Option<OnClick>,
    fill: Option<fn(&Colors) -> Hsla>,
    padding: f32,
    gap: f32,
}

impl Card {
    /// `label` names the card to screen readers. When it is pressed, say what that does.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: CardVariant::Filled,
            parts: Vec::new(),
            disabled: false,
            on_click: None,
            fill: None,
            padding: PADDING,
            gap: GAP,
        }
    }

    /// How it stands out.
    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The role it is filled with, instead of that of its variant.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// The padding inside, in dp; 16 by default. A negative value counts as 0.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    /// The room between two parts, in dp; 8 by default. A negative value counts as 0.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Add a title.
    pub fn title(mut self, text: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Title(text.into()));
        self
    }

    /// Add supporting text.
    pub fn body(mut self, text: impl Into<SharedString>) -> Self {
        self.parts.push(Part::Body(text.into()));
        self
    }

    /// Add anything else.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.parts.push(Part::Child(child.into_any_element()));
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

fn surface(variant: CardVariant, radius: f32, colors: &Colors) -> Div {
    let card = div()
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .rounded(px(radius))
        .text_color(colors.on_surface);
    match variant {
        CardVariant::Filled => card.bg(colors.surface_container_highest),
        CardVariant::Elevated => card.bg(colors.surface_container_low).shadow_sm(),
        CardVariant::Outlined => card
            .bg(colors.surface)
            .border(px(OUTLINE))
            .border_color(colors.outline_variant),
    }
}

/// The part drawn. Its text gets a node, unless `name`, the card's, already says it.
fn part(index: usize, part: Part, name: &str, colors: &Colors) -> AnyElement {
    let text = |size: (f32, f32), text: SharedString| {
        let line = if name.contains(text.as_ref()) {
            div().child(text).into_any_element()
        } else {
            a11y::text(("card-text", index), text).into_any_element()
        };
        div()
            .text_size(rems(size.0))
            .line_height(rems(size.1))
            .child(line)
    };
    match part {
        Part::Title(title) => text(TITLE, title)
            .font_weight(FontWeight::MEDIUM)
            .into_any_element(),
        Part::Body(body) => text(BODY, body)
            .text_color(colors.on_surface_variant)
            .into_any_element(),
        Part::Child(child) => child,
    }
}

/// The name of a pressable card: a screen reader stops on the card and reads nothing
/// else, so the title and the text follow the label.
fn pressed_name(label: &SharedString, parts: &[Part]) -> SharedString {
    parts.iter().fold(label.clone(), |name, part| match part {
        Part::Title(text) | Part::Body(text) if !name.contains(text.as_ref()) => {
            format!("{name}, {text}").into()
        }
        Part::Title(_) | Part::Body(_) | Part::Child(_) => name,
    })
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let pressed = self.on_click.is_some();
        let radius = Theme::shapes(cx).card;
        let name = if pressed {
            pressed_name(&self.label, &self.parts)
        } else {
            self.label
        };
        let drawn = surface(self.variant, radius, &colors)
            .when_some(self.fill, |card, fill| card.bg(fill(&colors)))
            .gap(px(self.gap))
            .p(px(self.padding))
            .when(pressed && !self.disabled, |card| {
                card.child(state_layer(colors.on_surface).rounded(px(radius)))
            })
            .children(
                self.parts
                    .into_iter()
                    .enumerate()
                    .map(|(index, p)| part(index, p, &name, &colors)),
            )
            .when(self.disabled, |card| card.opacity(DISABLED));

        if pressed {
            return pressable(
                self.id,
                Role::Button,
                name,
                self.disabled,
                colors.primary,
                self.on_click,
            )
            .flex_none()
            .w_full()
            .rounded(px(radius))
            .child(drawn)
            .into_any_element();
        }

        let selector = self.id.clone();
        let group = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Group)
            .aria_label(name)
            .flex()
            .flex_none()
            .w_full()
            .child(drawn);
        if self.disabled {
            flag(group, Flag::Disabled).into_any_element()
        } else {
            group.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    #![expect(clippy::arithmetic_side_effects, reason = "test positions")]

    use super::*;
    use crate::material::conformance;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext};

    #[gpui::test]
    fn a_pressed_card_follows_the_control_rules(cx: &mut TestAppContext) {
        conformance::check(
            cx,
            "Button",
            |id| id,
            |id, label, disabled, clicks| {
                Card::new(id, label.clone())
                    .title(label)
                    .disabled(disabled)
                    .on_click(move |_, _, _| clicks.add())
                    .into_any_element()
            },
        );
    }

    struct Banner(crate::test_support::Count);

    impl Render for Banner {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let retried = self.0.clone();
            div().w(px(320.0)).child(
                Card::new("offline", "No connection")
                    .body("No connection. Changes are kept on this phone.")
                    .child(
                        crate::material::button::Button::new("retry", "Retry")
                            .on_click(move |_, _, _| retried.add()),
                    ),
            )
        }
    }

    #[gpui::test]
    fn a_banner_is_a_card_whose_buttons_are_pressed(cx: &mut TestAppContext) {
        let retried = crate::test_support::Count::default();
        let (_, cx) = open(cx, |_, _| Banner(retried.clone()));
        crate::test_support::touch_tap(cx, "retry");
        assert_eq!(retried.get(), 1);
        let nodes = tree(cx);
        assert_eq!(conformance::node(&nodes, "No connection")["role"], "Group");
        assert_eq!(conformance::node(&nodes, "Retry")["role"], "Button");
    }

    struct Narrow;

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let long = "Enregistrer les modifications et fermer la fenêtre";
            div()
                .w(px(240.0))
                .child(Card::new("card", "Trip").title(long).body(long))
        }
    }

    struct Flush(bool);

    impl Render for Flush {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let part = |id: &'static str| {
                div()
                    .debug_selector(move || id.into())
                    .min_h(px(48.0))
                    .child(id)
            };
            let card = Card::new("card", "Rows")
                .child(part("first"))
                .child(part("second"))
                .variant(CardVariant::Outlined)
                .on_click(|_, _, _| {});
            let card = if self.0 {
                card.padding(0.0).gap(0.0)
            } else {
                card
            };
            div().w(px(240.0)).child(card)
        }
    }

    /// The radius of each quad of the size of `at`.
    fn corners(cx: &mut gpui::VisualTestContext, width: gpui::Pixels) -> Vec<f32> {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            quads
                .iter()
                .filter(|quad| quad.bounds.size.width.as_f32() / scale == f32::from(width))
                .map(|quad| quad.corner_radii.top_left.as_f32() / scale)
                .collect()
        })
    }

    #[gpui::test]
    fn padding_and_gap_are_16_and_8_until_changed(cx: &mut TestAppContext) {
        let (_, plain) = open(cx, |_, _| Flush(false));
        let first = plain.debug_bounds("first").unwrap();
        let second = plain.debug_bounds("second").unwrap();
        assert_eq!(second.top() - first.bottom(), px(GAP));
        // The card is inside the focus ring of the pressable.
        let inset = first.left() - plain.debug_bounds("card").unwrap().left();

        let (_, cx) = open(cx, |_, _| Flush(true));
        let first_flush = cx.debug_bounds("first").unwrap();
        let touching = cx.debug_bounds("second").unwrap();
        assert_eq!(first.left() - first_flush.left(), px(PADDING));
        assert_eq!(touching.top(), first_flush.bottom());
        assert_eq!(
            inset - px(PADDING),
            first_flush.left() - cx.debug_bounds("card").unwrap().left()
        );

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let card = cx.debug_bounds("card").unwrap();
        assert!(card.right() <= px(240.0) && card.size.height >= px(96.0));

        // The outlined card keeps its corners.
        let part = cx.debug_bounds("first").unwrap();
        let edge = crate::test_support::bordered(cx, crate::theme::Colors::light().outline_variant);
        assert!(!edge.is_empty());
        assert!(
            edge.iter().all(|quad| quad.left() <= part.left()),
            "{edge:?}"
        );
        let corners = corners(cx, part.size.width + px(2.0 * OUTLINE));
        let radius = crate::theme::Shapes::default().card;
        // gpui also paints straight strips of a rounded quad.
        assert!(corners.contains(&radius), "{corners:?}");
        let odd = corners
            .iter()
            .find(|&&corner| corner != radius && corner != 0.0);
        assert_eq!(odd, None, "{corners:?}");
    }

    #[gpui::test]
    fn a_still_card_is_a_named_group_that_grows_with_the_text(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Narrow);
        let small = cx.debug_bounds("card").unwrap();

        let node = conformance::node(&tree(cx), "Trip");
        assert_eq!(node["role"], "Group");
        assert!(!node["on_action"].to_string().contains("Click"));

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let large = cx.debug_bounds("card").unwrap();
        assert!(large.right() <= px(240.0), "{large:?}");
        assert!(large.size.height > small.size.height, "{small:?} {large:?}");
    }
}
