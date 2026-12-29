// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 floating action button, and the extended one with a label.
//!
//! ```rust,ignore
//! Fab::new("add", Icon::new(icon::CHECK, "Add")).on_click(add);
//! Fab::extended("compose", "Compose").leading_icon(PENCIL).on_click(compose);
//! ```
//!
//! <https://m3.material.io/components/floating-action-button/specs>
//! <https://m3.material.io/components/extended-fab/specs>
//! Numbers from the `Fab*Tokens` of androidx.compose.material3 (Apache-2.0):
//! <https://github.com/androidx/androidx/tree/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens>

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window, div, prelude::*, px, rems,
};

use crate::icon::{Icon, glyph};
use crate::pressable::{OnClick, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Sides of the three sizes, then their corner radii and icons.
const SMALL: f32 = 40.0;
const REGULAR: f32 = 56.0;
const LARGE: f32 = 96.0;
const SMALL_RADIUS: f32 = 12.0;
const REGULAR_RADIUS: f32 = 16.0;
const LARGE_RADIUS: f32 = 28.0;
const ICON: f32 = 24.0;
const LARGE_ICON: f32 = 36.0;
/// Beside the icon and the label of an extended button, and between them.
const EXTENDED_PADDING: f32 = 16.0;
const EXTENDED_GAP: f32 = 12.0;
/// Above and below a label that wraps.
const PADDING_Y: f32 = 8.0;
/// Label size and line, in rems so that they follow the text size.
const LABEL_SIZE: f32 = 0.875;
const LABEL_LINE: f32 = 1.25;

/// How big a button with an icon alone is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FabSize {
    /// 40 dp, in a 48 dp target.
    Small,
    /// 56 dp.
    #[default]
    Regular,
    /// 96 dp.
    Large,
}

/// What the button is filled with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FabColor {
    /// The primary container.
    #[default]
    Primary,
    /// The secondary container.
    Secondary,
    /// The tertiary container.
    Tertiary,
    /// A surface, with the icon in the primary colour.
    Surface,
}

impl FabColor {
    fn pair(self, c: &Colors) -> (Hsla, Hsla) {
        match self {
            Self::Primary => (c.primary_container, c.on_primary_container),
            Self::Secondary => (c.secondary_container, c.on_secondary_container),
            Self::Tertiary => (c.tertiary_container, c.on_tertiary_container),
            Self::Surface => (c.surface_container_high, c.primary),
        }
    }
}

/// The main action of a screen.
#[derive(IntoElement)]
pub struct Fab {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    extended: bool,
    size: FabSize,
    color: FabColor,
    lowered: bool,
    on_click: Option<OnClick>,
}

impl Fab {
    /// A button that shows `icon` alone.
    pub fn new(id: impl Into<ElementId>, icon: Icon) -> Self {
        let mut fab = Self::extended(id, icon.label().clone());
        fab.extended = false;
        fab.icon = Some(icon.path().clone());
        fab
    }

    /// A button that shows `label`; give it an icon with [`Fab::leading_icon`].
    pub fn extended(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            extended: true,
            size: FabSize::Regular,
            color: FabColor::Primary,
            lowered: false,
            on_click: None,
        }
    }

    /// An SVG drawn before the label of an extended button.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// The size of a button with an icon alone.
    pub fn size(mut self, size: FabSize) -> Self {
        self.size = size;
        self
    }

    /// What it is filled with.
    pub fn color(mut self, color: FabColor) -> Self {
        self.color = color;
        self
    }

    /// Without a shadow, for a button on a raised container.
    pub fn lowered(mut self, lowered: bool) -> Self {
        self.lowered = lowered;
        self
    }

    /// Runs on release, by touch, enter, space or a screen reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }
}

impl RenderOnce for Fab {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (fill, content) = self.color.pair(&colors);
        let (side, radius, icon) = match self.size {
            _ if self.extended => (REGULAR, REGULAR_RADIUS, ICON),
            FabSize::Small => (SMALL, SMALL_RADIUS, ICON),
            FabSize::Regular => (REGULAR, REGULAR_RADIUS, ICON),
            FabSize::Large => (LARGE, LARGE_RADIUS, LARGE_ICON),
        };
        let drawn = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .min_w_0()
            .min_h(px(side))
            .rounded(px(radius))
            .bg(fill)
            .when(!self.lowered, |element| element.shadow_md())
            .child(state_layer(content).rounded(px(radius)))
            .children(self.icon.map(|path| glyph(path, content, Some(icon))));
        let drawn = if self.extended {
            drawn
                .gap(px(EXTENDED_GAP))
                .px(px(EXTENDED_PADDING))
                .py(px(PADDING_Y))
                .child(
                    div()
                        .min_w_0()
                        .text_color(content)
                        .text_size(rems(LABEL_SIZE))
                        .line_height(rems(LABEL_LINE))
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.label.clone()),
                )
        } else {
            drawn.flex_none().w(px(side))
        };

        pressable(
            self.id,
            Role::Button,
            self.label,
            false,
            colors.primary,
            self.on_click,
        )
        .rounded(px(radius))
        .child(drawn)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, size};

    use super::*;
    use crate::icon::CLOSE;
    use crate::test_support::{Count, open, press, swipe, tree};

    struct Page(Count);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.0.clone();
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    Fab::new("small", Icon::new(CLOSE, "Small"))
                        .size(FabSize::Small)
                        .on_click(move |_, _, _| clicks.add()),
                )
                .child(Fab::new("large", Icon::new(CLOSE, "Large")).size(FabSize::Large))
                .child(div().w(px(240.0)).flex().child(Fab::extended(
                    "long",
                    "Enregistrer les modifications et fermer la fenêtre",
                )))
        }
    }

    #[gpui::test]
    fn follows_the_press_rules(cx: &mut TestAppContext) {
        let clicks = Count::default();
        let (_, cx) = open(cx, |_, _| Page(clicks.clone()));
        let small = cx.debug_bounds("small").unwrap();
        assert_eq!(small.size, size(px(48.0), px(48.0)));
        assert!(cx.debug_bounds("large").unwrap().size.width >= px(96.0));

        crate::test_support::touch_tap(cx, "small");
        swipe(cx, small.center(), px(100.0));
        press(cx, "tab");
        press(cx, "enter");
        press(cx, "space");
        assert_eq!(clicks.get(), 3);

        let nodes = tree(cx);
        let node = nodes.iter().find(|n| n["label"] == "Small").unwrap();
        assert_eq!(node["role"], "Button");

        let short = cx.debug_bounds("long").unwrap();
        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        let long = cx.debug_bounds("long").unwrap();
        assert!(long.right() <= px(240.0), "{long:?}");
        assert!(long.size.height > short.size.height);
    }
}
