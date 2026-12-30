// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by the shared fork (c-noblet/gpui-mobile).

//! The Material 3 list item: a headline, with what goes around it.
//!
//! ```rust,ignore
//! ListTile::new("mail-1", "Lunch on Friday?")
//!     .supporting("Are you free at noon?")
//!     .leading_icon(MAIL)
//!     .trailing_text("10:24")
//!     .on_click(open);
//! ```
//!
//! A screen reader is given one node: the headline, the other texts after it. A control
//! given to [`ListTile::trailing`] is a node of its own when the tile has no `on_click`.
//!
//! **Named actions.** [`ListTile::action`] adds what a screen reader can do with the row
//! besides pressing it. On Android they are custom actions of the tile's node, in TalkBack's
//! actions menu. On iOS, and for a disabled tile, each is a button of its own named after
//! the headline and the action. Neither touch nor the keyboard reaches them.
//!
//! A long headline wraps. [`ListTile::single_line`] cuts it with "…" instead.
//!
//! <https://m3.material.io/components/lists/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`ListTokens`] and [`ListItem.kt`].
//!
//! [`ListTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ListTokens.kt
//! [`ListItem.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/ListItem.kt

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, SharedString, Stateful, Window, div,
    prelude::*, px, rems, transparent_black,
};

use crate::a11y::{Flag, Named, SPOKEN, actions_on_node, declare, flag, spoken_action};
use crate::icon::glyph;
use crate::pressable::{OnClick, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Height with a headline alone, with one more text, and with two.
const HEIGHTS: [f32; 3] = [56.0, 72.0, 88.0];
/// Padding on the left and right.
const SIDE: f32 = 16.0;
/// Padding above and below, then the same with three texts.
const PADDING_Y: [f32; 2] = [8.0, 12.0];
/// Room between two parts of the row.
const GAP: f32 = 16.0;
/// Corner radius of a selected tile.
const SELECTED_RADIUS: f32 = 16.0;
/// What `pressable` keeps around what is drawn: its gap and its focus ring.
const INSET: f32 = 4.0;
/// Headline size and line, in rems so that they follow the text size.
const HEADLINE: (f32, f32) = (1.0, 1.5);
/// Supporting text size and line.
const SUPPORTING: (f32, f32) = (0.875, 1.25);
/// Overline and trailing text size and line.
const SMALL: (f32, f32) = (0.6875, 1.0);
/// Opacity of a disabled tile's content.
const DISABLED: f32 = 0.38;

/// One row of a list. It takes the width of its parent.
#[derive(IntoElement)]
pub struct ListTile {
    id: ElementId,
    headline: SharedString,
    overline: Option<SharedString>,
    supporting: Option<SharedString>,
    leading_icon: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing_text: Option<SharedString>,
    trailing_icon: Option<SharedString>,
    trailing: Option<AnyElement>,
    /// Spoken after the texts, and not shown.
    state: Option<SharedString>,
    selected: Option<bool>,
    disabled: bool,
    single_line: bool,
    on_click: Option<OnClick>,
    actions: Vec<Named>,
}

impl ListTile {
    /// A tile that shows `headline`.
    pub fn new(id: impl Into<ElementId>, headline: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            headline: headline.into(),
            overline: None,
            supporting: None,
            leading_icon: None,
            leading: None,
            trailing_text: None,
            trailing_icon: None,
            trailing: None,
            state: None,
            selected: None,
            disabled: false,
            single_line: false,
            on_click: None,
            actions: Vec::new(),
        }
    }

    /// Text above the headline.
    pub fn overline(mut self, text: impl Into<SharedString>) -> Self {
        self.overline = Some(text.into());
        self
    }

    /// Text under the headline.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// An SVG at the start. It says nothing.
    pub fn leading_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.leading_icon = Some(path.into());
        self
    }

    /// Anything else at the start, such as an avatar.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Short text at the end.
    pub fn trailing_text(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing_text = Some(text.into());
        self
    }

    /// An SVG at the end. It says nothing.
    pub fn trailing_icon(mut self, path: impl Into<SharedString>) -> Self {
        self.trailing_icon = Some(path.into());
        self
    }

    /// Anything else at the end. A control here needs a tile without `on_click`.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Whether it is the chosen one of its list.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Greyed, and neither pressed nor focused.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keep the headline on one line, ending in "…" when it is too long, instead of
    /// wrapping it. A screen reader still says all of it.
    pub fn single_line(mut self) -> Self {
        self.single_line = true;
        self
    }

    /// Makes the tile pressable. It runs on release, by touch, enter, space or a screen
    /// reader.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// One more thing a screen reader can do with the row, named `label`. See the
    /// [module](self).
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        run: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.actions.push((label.into(), Rc::new(run)));
        self
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub(crate) fn set_on_click(&mut self, on_click: OnClick) {
        self.on_click = Some(on_click);
    }

    /// Adds what the row cannot tell a screen reader, such as "expanded".
    pub(crate) fn state(mut self, state: SharedString) -> Self {
        self.state = Some(state);
        self
    }

    fn spoken(&self) -> SharedString {
        let parts = [
            self.overline.as_ref(),
            Some(&self.headline),
            self.supporting.as_ref(),
            self.trailing_text.as_ref(),
            self.state.as_ref(),
        ];
        let parts: Vec<&str> = parts.into_iter().flatten().map(AsRef::as_ref).collect();
        parts.join(", ").into()
    }

    /// The number of texts stacked in the middle, from 0.
    fn lines(&self) -> usize {
        usize::from(self.overline.is_some()).saturating_add(usize::from(self.supporting.is_some()))
    }
}

/// The colours of the headline and of everything around it.
fn content(selected: bool, disabled: bool, colors: &Colors) -> (Hsla, Hsla) {
    if disabled {
        let grey = colors.on_surface.opacity(DISABLED);
        (grey, grey)
    } else if selected {
        (colors.on_secondary_container, colors.on_secondary_container)
    } else {
        (colors.on_surface, colors.on_surface_variant)
    }
}

/// The colour of the icons: `role` at rest, else that of the texts around the headline.
fn icons(selected: bool, disabled: bool, role: fn(&Colors) -> Hsla, colors: &Colors) -> Hsla {
    if selected || disabled {
        content(selected, disabled, colors).1
    } else {
        role(colors)
    }
}

fn text(size: (f32, f32), color: Hsla, text: SharedString) -> Div {
    div()
        .text_size(rems(size.0))
        .line_height(rems(size.1))
        .text_color(color)
        .child(text)
}

impl ListTile {
    /// The row, `inset` smaller on every side than the tile.
    fn draw(self, inset: f32, icon: fn(&Colors) -> Hsla, colors: &Colors) -> Div {
        let lines = self.lines();
        let selected = self.selected == Some(true);
        let (main, other) = content(selected, self.disabled, colors);
        let icons = icons(selected, self.disabled, icon, colors);
        let fill = if selected {
            colors.secondary_container
        } else {
            transparent_black()
        };
        let middle = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .children(self.overline.map(|t| text(SMALL, other, t)))
            .child(
                text(HEADLINE, main, self.headline)
                    .when(self.single_line, |headline| headline.truncate()),
            )
            .children(self.supporting.map(|t| text(SUPPORTING, other, t)));
        let height = HEIGHTS.get(lines).copied().unwrap_or_default();
        let padding = PADDING_Y[usize::from(lines > 1)];

        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .min_w_0()
            .min_h(px(height - 2.0 * inset))
            .px(px(SIDE - inset))
            .py(px(padding - inset))
            .rounded(px(radius(selected)))
            .bg(fill)
            .children(self.leading_icon.map(|path| glyph(path, icons, None)))
            .children(self.leading.map(|element| div().flex_none().child(element)))
            .child(middle)
            .children(
                self.trailing_text
                    .map(|t| text(SMALL, other, t).flex_none()),
            )
            .children(self.trailing_icon.map(|path| glyph(path, icons, None)))
            .children(
                self.trailing
                    .map(|element| div().flex_none().child(element)),
            )
    }
}

/// What a [`SwipeRow`](super::SwipeRow) or a [`ReorderItem`](super::ReorderItem) shows. A
/// tile is kept as one, so that the row can give it its actions.
pub(crate) enum RowContent {
    Tile(Box<ListTile>),
    Other(AnyElement),
}

impl RowContent {
    /// The tile, when its node can hold the row's actions.
    pub(crate) fn takes_actions(&self) -> bool {
        actions_on_node() && matches!(self, Self::Tile(tile) if !tile.is_disabled())
    }

    /// The content, with `actions` on the tile's node where [`RowContent::takes_actions`].
    pub(crate) fn draw(self, actions: Vec<Named>) -> AnyElement {
        match self {
            Self::Tile(mut tile) => {
                tile.actions.extend(actions);
                tile.into_any_element()
            }
            Self::Other(element) => element,
        }
    }
}

/// Puts the named actions of a tile on its node, or on nodes of their own along its bottom.
fn named(
    element: Stateful<Div>,
    headline: &SharedString,
    actions: Vec<Named>,
    disabled: bool,
) -> Stateful<Div> {
    if actions.is_empty() {
        return element;
    }
    // A disabled tile's node is flagged, which leaves no room for custom actions.
    if actions_on_node() && !disabled {
        return declare(element, headline, None, actions);
    }
    let mut bottom = 0.0;
    let nodes = actions
        .into_iter()
        .enumerate()
        .map(|(index, (label, run))| {
            let node = spoken_action(
                ("tile-action", index),
                format!("{headline}, {label}"),
                move |window, cx| run(&ClickEvent::default(), window, cx),
            )
            .bottom(px(bottom));
            bottom += SPOKEN;
            node
        });
    element.relative().children(nodes.collect::<Vec<_>>())
}

fn radius(selected: bool) -> f32 {
    if selected { SELECTED_RADIUS } else { 0.0 }
}

impl RenderOnce for ListTile {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let icon = Theme::roles(cx).icon;
        let spoken = self.spoken();
        let id = self.id.clone();
        let (selected, disabled) = (self.selected, self.disabled);
        let radius = radius(selected == Some(true));
        let headline = self.headline.clone();
        let actions = std::mem::take(&mut self.actions);

        let Some(on_click) = self.on_click.clone() else {
            let selector = id.clone();
            let item = div()
                .id(id)
                .debug_selector(move || selector.to_string())
                .role(Role::ListItem)
                .aria_label(spoken)
                .when_some(selected, |item, selected| item.aria_selected(selected))
                .flex()
                .flex_none()
                .w_full()
                .child(self.draw(0.0, icon, &colors));
            let item = if disabled {
                flag(item, Flag::Disabled)
            } else {
                item
            };
            return named(item, &headline, actions, disabled).into_any_element();
        };

        let (main, _) = content(selected == Some(true), disabled, &colors);
        let drawn = self.draw(INSET, icon, &colors).when(!disabled, |row| {
            row.child(state_layer(main).rounded(px(radius)))
        });
        let item = pressable(
            id,
            Role::Button,
            spoken,
            disabled,
            colors.primary,
            Some(on_click),
        )
        .when_some(selected, |item, selected| item.aria_selected(selected))
        .flex_none()
        .w_full()
        .rounded(px(radius))
        .child(drawn);
        named(item, &headline, actions, disabled).into_any_element()
    }
}

#[cfg(test)]
mod tests;
