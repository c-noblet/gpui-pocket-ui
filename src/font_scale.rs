//! The text size of the system, applied to everything under the root of a window.

use std::panic::Location;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Style, Window, relative,
};

/// Draws `child` with the window's rem multiplied by `scale`.
///
/// The child is laid out on its own during prepaint, so that what measures text while
/// the layout is computed reads the same rem as what draws it.
pub(crate) struct FontScaled {
    child: AnyElement,
    scale: f32,
}

impl FontScaled {
    /// `child` itself at a scale of 1.
    pub(crate) fn wrap(child: impl IntoElement, scale: f32) -> AnyElement {
        let child = child.into_any_element();
        if (scale - 1.0).abs() < f32::EPSILON {
            return child;
        }
        Self { child, scale }.into_any_element()
    }

    #[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
    fn rem(&self, window: &Window) -> Option<Pixels> {
        Some(window.rem_size() * self.scale)
    }
}

impl Element for FontScaled {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let rem = self.rem(window);
        window.with_rem_size(rem, |window| {
            self.child.layout_as_root(bounds.size.into(), window, cx);
            self.child.prepaint_at(bounds.origin, window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let rem = self.rem(window);
        window.with_rem_size(rem, |window| self.child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, VisualTestContext, div, prelude::*, px, rems};

    use super::*;
    use crate::material::Ruby;
    use crate::overlay::OverlayHost;
    use crate::test_support::open;

    struct Page {
        scale: f32,
        follows: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let page = div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    div()
                        .debug_selector(|| "box".into())
                        .flex_none()
                        .w(rems(10.0))
                        .h(px(10.0)),
                )
                // Measures its text while the layout is computed.
                .child(div().debug_selector(|| "measured".into()).child(Ruby::new(
                    "kana",
                    "word word word word word word word word",
                    "reading",
                )));
            let host = OverlayHost::new(page).font_scale(self.scale);
            if self.follows {
                host
            } else {
                host.ignore_system_font_scale()
            }
        }
    }

    fn sizes(cx: &mut VisualTestContext) -> (f32, f32) {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let wide = cx.debug_bounds("box").unwrap().size.width;
        let high = cx.debug_bounds("measured").unwrap().size.height;
        (f32::from(wide), f32::from(high))
    }

    #[gpui::test]
    fn the_scale_multiplies_the_rem_of_the_app_live(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, |_, _| Page {
            scale: 1.0,
            follows: true,
        });
        let (width, height) = sizes(cx);
        assert_eq!(width, 160.0);

        page.update(cx, |page, _| page.scale = 2.0);
        let (scaled, taller) = sizes(cx);
        assert_eq!(scaled, 320.0);
        assert!(taller > height * 1.5, "{height} {taller}");

        cx.update(|window, _| window.set_rem_size(px(20.0)));
        assert_eq!(sizes(cx).0, 400.0);

        page.update(cx, |page, _| page.follows = false);
        assert_eq!(sizes(cx).0, 200.0);
    }
}
