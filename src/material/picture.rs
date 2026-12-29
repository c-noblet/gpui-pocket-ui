//! An image with what is shown while it loads, what is shown when it cannot, and words for
//! those who do not see it.
//!
//! ```rust,ignore
//! Picture::new("photo", "photos/lyon.png", "The harbour at night")
//!     .loading_label("Loading the photo")
//!     .error_label("The photo could not be loaded");
//! ```
//!
//! The source is any [`ImageSource`] of `gpui`: an asset of the app, a file, decoded bytes,
//! or an address if the app gave `gpui` an HTTP client. `gpui` shows the loading state only
//! when loading takes more than 200 ms.
//!
//! It is as wide as its parent, 16 by 9 unless said otherwise, and crops the image to fill
//! that shape. An empty `alt` marks an image that only decorates: a screen reader is not
//! told of it.
//!
//! Material 3 has no specification for images.

use gpui::accesskit::Role;
use gpui::{
    App, ElementId, ImageSource, ObjectFit, SharedString, StyledImage, Window, div, img,
    prelude::*, px, rems,
};

use super::progress_indicator::CircularProgressIndicator;
use crate::icon::{self, glyph};
use crate::theme::{Colors, Theme};

/// Corner radius.
const RADIUS: f32 = 12.0;
/// Width over height unless said otherwise.
const RATIO: f32 = 16.0 / 9.0;
/// Side of the icon of a failed image.
const ICON: f32 = 48.0;
/// Room between the parts of the error state.
const GAP: f32 = 8.0;
/// Text size and line of the error, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);

/// An image and its states.
#[derive(IntoElement)]
pub struct Picture {
    id: ElementId,
    source: ImageSource,
    alt: SharedString,
    loading_label: Option<SharedString>,
    error_label: Option<SharedString>,
    ratio: f32,
    fit: ObjectFit,
}

impl Picture {
    /// `alt` says what the image shows.
    pub fn new(
        id: impl Into<ElementId>,
        source: impl Into<ImageSource>,
        alt: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            alt: alt.into(),
            loading_label: None,
            error_label: None,
            ratio: RATIO,
            fit: ObjectFit::Cover,
        }
    }

    /// Said while it loads; `alt` without it.
    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = Some(label.into());
        self
    }

    /// Shown and said when it cannot be loaded; `alt` without it.
    pub fn error_label(mut self, label: impl Into<SharedString>) -> Self {
        self.error_label = Some(label.into());
        self
    }

    /// Width over height; 16 by 9 by default.
    pub fn aspect(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }

    /// Show the whole image inside its shape instead of cropping it.
    pub fn contain(mut self) -> Self {
        self.fit = ObjectFit::Contain;
        self
    }
}

fn loading(label: SharedString) -> gpui::AnyElement {
    div()
        .debug_selector(|| "picture-loading".into())
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(CircularProgressIndicator::new("picture-spinner", label))
        .into_any_element()
}

fn failed(label: SharedString, shown: bool, colors: Colors) -> gpui::AnyElement {
    div()
        .id("picture-error")
        .debug_selector(|| "picture-error".into())
        .role(Role::Status)
        .aria_label(label.clone())
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(GAP))
        .p(px(GAP))
        .text_center()
        .text_size(rems(TEXT.0))
        .line_height(rems(TEXT.1))
        .text_color(colors.on_surface_variant)
        .child(glyph(
            icon::BROKEN_IMAGE.into(),
            colors.on_surface_variant,
            Some(ICON),
        ))
        .when(shown, |element| element.child(label))
        .into_any_element()
}

impl RenderOnce for Picture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let waiting = self.loading_label.unwrap_or_else(|| self.alt.clone());
        let shown = self.error_label.is_some();
        let error = self.error_label.unwrap_or_else(|| self.alt.clone());
        let image = img(self.source)
            .size_full()
            .rounded(px(RADIUS))
            .object_fit(self.fit)
            .with_loading(move || loading(waiting.clone()))
            .with_fallback(move || failed(error.clone(), shown, colors))
            // gpui remembers since when an image loads only for one that has an id.
            .id("picture-image");
        let selector = self.id.clone();
        let frame = div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .w_full()
            .flex_none()
            .aspect_ratio(self.ratio)
            .overflow_hidden()
            .rounded(px(RADIUS))
            .bg(colors.surface_container_highest)
            .child(image);
        if self.alt.is_empty() {
            frame
        } else {
            frame.role(Role::Image).aria_label(self.alt)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::material::conformance;
    use crate::test_support::{open, tree};

    struct Page(&'static str);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let source: ImageSource = match self.0 {
                "never" => ImageSource::from(|_: &mut Window, _: &mut App| None),
                "drawn" => std::sync::Arc::new(gpui::Image::from_bytes(
                    gpui::ImageFormat::Svg,
                    br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>"#.to_vec(),
                ))
                .into(),
                path => path.into(),
            };
            div().w(px(320.0)).child(
                Picture::new("photo", source, "The harbour")
                    .loading_label("Loading")
                    .error_label("No photo")
                    .aspect(2.0),
            )
        }
    }

    #[gpui::test]
    fn an_image_has_its_shape_and_its_words(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page("drawn"));
        assert_eq!(cx.debug_bounds("photo").unwrap().size.height, px(160.0));
        assert!(cx.debug_bounds("picture-error").is_none());
        assert_eq!(conformance::node(&tree(cx), "The harbour")["role"], "Image");
    }

    #[gpui::test]
    fn a_missing_image_says_so(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page("absent/photo.png"));
        cx.run_until_parked();
        assert!(cx.debug_bounds("picture-error").is_some());
        assert_eq!(conformance::node(&tree(cx), "No photo")["role"], "Status");
    }

    #[gpui::test]
    fn a_slow_image_shows_that_it_loads(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, |_, _| Page("never"));
        // gpui waits 200 ms of real time before it shows the loading state.
        std::thread::sleep(Duration::from_millis(250));
        cx.executor().advance_clock(Duration::from_millis(250));
        cx.update(|_, app| page.update(app, |_, context| context.notify()));
        cx.run_until_parked();
        assert!(cx.debug_bounds("picture-loading").is_some());
    }
}
