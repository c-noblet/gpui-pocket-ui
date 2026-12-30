// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! An avatar: a person or a group as a circle with a picture, initials or an icon.
//!
//! ```rust,ignore
//! Avatar::new("jane", "Jane Doe").initials("JD").status(AvatarStatus::Active, "Online");
//! ```
//!
//! It is not pressed. Its size follows the text size, so that initials stay inside.
//!
//! Material 3 has no such component: the circle is the leading avatar of a list item,
//! 40 dp, `primary container`, title medium.
//!
//! <https://m3.material.io/components/lists/specs>
//!
//! The numbers come from [`ListTokens`] of androidx.compose.material3 (Apache-2.0).
//!
//! [`ListTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ListTokens.kt

use gpui::accesskit::Role;
use gpui::{
    App, Div, ElementId, FontWeight, Hsla, ImageSource, ObjectFit, SharedString, Window, div, img,
    prelude::*, px, rems,
};

use crate::icon::glyph;
use crate::theme::{Colors, Theme};

/// Default diameter.
const SIZE: f32 = 40.0;
/// The size of one rem.
const REM: f32 = 16.0;
/// Size of the initials, as a part of the diameter.
const TEXT: f32 = 0.4;
/// Size of the icon and of the status dot, as parts of the diameter.
const ICON: f32 = 0.6;
const DOT: f32 = 0.3;
/// Width of the ring that sets an avatar apart from what is under it.
const RING: f32 = 2.0;

/// What the dot of an avatar stands for. The app gives the word for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarStatus {
    /// Here now.
    Active,
    /// Not to be disturbed.
    Busy,
    /// Gone for a while.
    Away,
    /// Not there.
    Offline,
}

impl AvatarStatus {
    fn color(self, colors: &Colors) -> Hsla {
        match self {
            AvatarStatus::Active => colors.primary,
            AvatarStatus::Busy => colors.error,
            AvatarStatus::Away => colors.tertiary,
            AvatarStatus::Offline => colors.outline,
        }
    }
}

/// A circle that stands for someone.
#[derive(IntoElement)]
pub struct Avatar {
    id: ElementId,
    label: SharedString,
    initials: Option<SharedString>,
    icon: Option<SharedString>,
    image: Option<ImageSource>,
    status: Option<(AvatarStatus, SharedString)>,
    size: f32,
    ring: bool,
    fill: Option<fn(&Colors) -> Hsla>,
}

impl Avatar {
    /// `label` names who it is to screen readers. Give it initials, an icon or a picture.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            initials: None,
            icon: None,
            image: None,
            status: None,
            size: SIZE,
            ring: false,
            fill: None,
        }
    }

    /// One or two letters.
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// An SVG, shown without a picture or initials.
    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// A picture, shown over the rest.
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// A dot, spoken after the label as `word`.
    pub fn status(mut self, status: AvatarStatus, word: impl Into<SharedString>) -> Self {
        self.status = Some((status, word.into()));
        self
    }

    /// The diameter in dp at 100 % text; 40 by default.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colour of what the avatar is on, `surface` without it: that of the ring and
    /// of the edge of the status dot.
    pub fn fill(mut self, fill: fn(&Colors) -> Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    /// A ring of the colour behind, for avatars that overlap; see [`Avatar::fill`].
    pub fn ring(mut self) -> Self {
        self.ring = true;
        self
    }
}

fn dot(status: AvatarStatus, size: f32, behind: Hsla, colors: &Colors) -> Div {
    div()
        .absolute()
        .bottom_0()
        .right_0()
        .size(rems(size * DOT / REM))
        .rounded_full()
        .border(px(RING))
        .border_color(behind)
        .bg(status.color(colors))
}

impl RenderOnce for Avatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let size = self.size;
        let behind = self.fill.map_or(colors.surface, |fill| fill(&colors));
        let spoken: SharedString = match &self.status {
            Some((_, word)) => format!("{}, {word}", self.label).into(),
            None => self.label,
        };
        let face = div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .overflow_hidden()
            .rounded_full()
            .bg(colors.primary_container)
            .text_color(colors.on_primary_container)
            .when(self.ring, |face| face.border(px(RING)).border_color(behind));
        let face = match (self.image, self.initials, self.icon) {
            (Some(source), ..) => face.child(
                img(source)
                    .size_full()
                    .rounded_full()
                    .object_fit(ObjectFit::Cover),
            ),
            (None, Some(initials), _) => face
                .text_size(rems(size * TEXT / REM))
                .line_height(rems(size * ICON / REM))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .child(initials),
            (None, None, Some(path)) => face.child(
                glyph(path, colors.on_primary_container, None).size(rems(size * ICON / REM)),
            ),
            (None, None, None) => face,
        };
        let selector = self.id.clone();

        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Image)
            .aria_label(spoken)
            .relative()
            .flex_none()
            .size(rems(size / REM))
            .child(face)
            .children(
                self.status
                    .map(|(status, _)| dot(status, size, behind, &colors)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon::CHECK;
    use crate::material::conformance::node;
    use crate::test_support::{open, tree};
    use gpui::{Context, Render, TestAppContext, size};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .items_start()
                .child(
                    Avatar::new("jane", "Jane Doe")
                        .initials("JD")
                        .status(AvatarStatus::Away, "Away"),
                )
                .child(Avatar::new("team", "Team").icon(CHECK).size(56.0).ring())
        }
    }

    #[gpui::test]
    fn it_is_a_named_picture_that_grows_with_the_text(cx: &mut TestAppContext) {
        let (_, cx) = open(cx, |_, _| Page);
        assert_eq!(
            cx.debug_bounds("jane").unwrap().size,
            size(px(SIZE), px(SIZE))
        );
        assert_eq!(cx.debug_bounds("team").unwrap().size.width, px(56.0));

        let nodes = tree(cx);
        assert_eq!(node(&nodes, "Jane Doe, Away")["role"], "Image");
        assert_eq!(node(&nodes, "Team")["role"], "Image");

        cx.update(|window, _| {
            window.set_rem_size(px(32.0));
            window.refresh();
        });
        cx.run_until_parked();
        assert_eq!(
            cx.debug_bounds("jane").unwrap().size,
            size(px(2.0 * SIZE), px(2.0 * SIZE))
        );
    }
}
