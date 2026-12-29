//! Icons: an SVG drawn in one colour, with a label a screen reader speaks.
//!
//! The SVG is loaded through the app's [`AssetSource`]. Wrap it in [`Assets`],
//! or the icons of this crate are not drawn:
//!
//! ```rust,ignore
//! Application::with_platform(platform).with_assets(Assets::new(MyAssets));
//! // Without assets of its own:
//! Application::with_platform(platform).with_assets(Assets::new(()));
//! // On iOS, under gpui-pocket:
//! gpui_pocket::ios::ffi::set_app_callback_with_assets(Assets::new(MyAssets), callback);
//! ```

use std::borrow::Cow;

use gpui::{AssetSource, Hsla, SharedString, Svg, prelude::*, px, svg};

macro_rules! shipped {
    ($($(#[$doc:meta])* $name:ident = $file:literal;)*) => {
        $($(#[$doc])* pub const $name: &str = concat!("pocket-ui/icons/", $file);)*

        const SHIPPED: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../assets/icons/", $file)))),*
        ];
    };
}

shipped! {
    /// A tick.
    CHECK = "check.svg";
    /// A cross.
    CLOSE = "close.svg";
    /// The arrow that goes back.
    ARROW_BACK = "arrow_back.svg";
    /// An arrow up: sorted from the smallest.
    ARROW_UPWARD = "arrow_upward.svg";
    /// An arrow down: sorted from the largest.
    ARROW_DOWNWARD = "arrow_downward.svg";
    /// The small arrow of a drop-down.
    ARROW_DROP_DOWN = "arrow_drop_down.svg";
    /// A chevron pointing right.
    CHEVRON = "chevron_right.svg";
    /// Three lines: a menu or a drawer.
    MENU = "menu.svg";
    /// Three dots: more actions.
    MORE = "more_vert.svg";
    /// Two lines: what is held to drag a row.
    DRAG_HANDLE = "drag_handle.svg";
    /// A picture torn in two: an image that could not be loaded.
    BROKEN_IMAGE = "broken_image.svg";
    /// A magnifying glass.
    SEARCH = "search.svg";
    /// A plus sign.
    ADD = "add.svg";
    /// A minus sign.
    REMOVE = "remove.svg";
    /// A chevron pointing left.
    CHEVRON_LEFT = "chevron_left.svg";
    /// The outline of a star.
    STAR = "star.svg";
    /// A full star.
    STAR_FILLED = "star_filled.svg";
}

/// The side of an icon.
const SIZE: f32 = 24.0;

/// An icon that is the only content of a control, so it has to say what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    path: SharedString,
    label: SharedString,
}

impl Icon {
    /// `path` is an SVG in the app's assets or one of this module's constants;
    /// `label` is what a screen reader says, in the app's language.
    pub fn new(path: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            path: path.into(),
            label: label.into(),
        }
    }

    /// Where the SVG is.
    pub fn path(&self) -> &SharedString {
        &self.path
    }

    /// What a screen reader says.
    pub fn label(&self) -> &SharedString {
        &self.label
    }
}

/// The drawing of an icon, `size` dp wide.
pub(crate) fn glyph(path: SharedString, color: Hsla, size: Option<f32>) -> Svg {
    svg()
        .path(path)
        .flex_none()
        .size(px(size.unwrap_or(SIZE)))
        .text_color(color)
}

/// The icons of this crate and the app's own assets, as one [`AssetSource`].
#[derive(Debug, Clone, Copy, Default)]
pub struct Assets<A = ()>(A);

impl<A: AssetSource> Assets<A> {
    /// `app` serves every path that is not one of this crate's icons.
    pub fn new(app: A) -> Self {
        Self(app)
    }
}

impl<A: AssetSource> AssetSource for Assets<A> {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match SHIPPED.iter().find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(*bytes))),
            None => self.0.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut listed = self.0.list(path)?;
        listed.extend(
            SHIPPED
                .iter()
                .filter(|(name, _)| name.starts_with(path))
                .map(|(name, _)| SharedString::from(*name)),
        );
        Ok(listed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct App;

    impl AssetSource for App {
        fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
            Ok((path == "app/logo.svg").then_some(Cow::Borrowed(b"logo".as_slice())))
        }

        fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
            Ok(vec!["app/logo.svg".into()])
        }
    }

    #[test]
    fn serves_the_app_and_the_shipped_icons() {
        let assets = Assets::new(App);

        let logo = assets.load("app/logo.svg").unwrap().unwrap();
        assert_eq!(&*logo, b"logo");
        for (path, _) in SHIPPED {
            assert!(assets.load(path).unwrap().is_some(), "{path}");
        }
        assert!(assets.load("app/absent.svg").unwrap().is_none());

        let all = assets.list("").unwrap();
        assert!(all.contains(&"app/logo.svg".into()));
        assert!(all.contains(&SharedString::from(CLOSE)));
    }

    #[gpui::test]
    fn every_shipped_icon_renders(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            for (path, bytes) in SHIPPED {
                let frame = cx.svg_renderer().render_single_frame(bytes, 1.0);
                assert!(frame.is_ok(), "{path}");
            }
        });
    }
}
