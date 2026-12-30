// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! The Material 3 snackbar: a short message over the page, one at a time.
//!
//! The app keeps one [`SnackbarHost`] and puts it where the messages appear:
//!
//! ```rust,ignore
//! let bars = cx.new(|_| SnackbarHost::new("messages"));
//! Scaffold::new("mails", "Mails").snackbar(bars.clone());
//! bars.update(cx, |bars, cx| {
//!     bars.show(Snackbar::new("Mail deleted").action("Undo", undo), cx);
//! });
//! ```
//!
//! Each message is said as it appears, through [`gpui_pocket::announce`] (Android only),
//! without moving the focus of the screen reader. [`SnackbarHost::announce_with`] replaces
//! that call.
//!
//! A snackbar takes no focus. With an action it stays until it is pressed or dismissed;
//! without one it leaves after four seconds.
//!
//! When the message, the action and the close button do not fit on one line, the message
//! takes the full width and the two buttons stand together under it, at the end. The
//! width is that of the last frame, so the first one goes by the width of the window.
//!
//! <https://m3.material.io/components/snackbar/specs>
//!
//! The numbers come from the source of androidx.compose.material3 (Apache-2.0):
//! [`SnackbarTokens`], [`Snackbar.kt`] and [`SnackbarHost.kt`].
//!
//! [`SnackbarTokens`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SnackbarTokens.kt
//! [`Snackbar.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Snackbar.kt
//! [`SnackbarHost.kt`]: https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/SnackbarHost.kt

use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use gpui::accesskit::Role;
use gpui::{
    App, ClickEvent, Context, Div, ElementId, Entity, FontWeight, Hsla, Pixels, SharedString,
    Stateful, Task, Window, canvas, div, prelude::*, px, rems,
};

use super::words::line_width;
use crate::icon::{Icon, glyph};
use crate::pressable::{CONTAINER, OnClick, TARGET, pressable, state_layer};
use crate::theme::{ButtonText, Colors, Theme};

/// Least height.
const HEIGHT: f32 = 48.0;
/// Widest snackbar.
const MAX_WIDTH: f32 = 600.0;
/// Padding at the start, and at the end without a button.
const SIDE: f32 = 16.0;
/// Padding at the end with a button.
const BUTTON_SIDE: f32 = 8.0;
/// Padding above and below the message.
const PADDING_Y: f32 = 14.0;
/// Least width of the message before the buttons go under it.
const MESSAGE_WIDTH: f32 = 160.0;
/// Padding beside the label of the action.
const ACTION_PADDING: f32 = 12.0;
/// What `pressable` keeps around what is drawn, on the two sides together.
const INSET: f32 = 8.0;
/// Text size and line, in rems so that they follow the text size.
const TEXT: (f32, f32) = (0.875, 1.25);

/// How long a snackbar stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnackbarDuration {
    /// Four seconds.
    Short,
    /// Ten seconds.
    Long,
    /// Until it is pressed or dismissed.
    Indefinite,
}

impl SnackbarDuration {
    fn time(self) -> Option<Duration> {
        match self {
            SnackbarDuration::Short => Some(Duration::from_secs(4)),
            SnackbarDuration::Long => Some(Duration::from_secs(10)),
            SnackbarDuration::Indefinite => None,
        }
    }
}

/// One message, given to [`SnackbarHost::show`].
pub struct Snackbar {
    message: SharedString,
    action: Option<(SharedString, OnClick)>,
    close: Option<Icon>,
    duration: Option<SnackbarDuration>,
}

impl Snackbar {
    /// A message without a button.
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
            action: None,
            close: None,
            duration: None,
        }
    }

    /// A button. Pressing it runs `on_click` and dismisses the snackbar.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(on_click)));
        self
    }

    /// A button that only dismisses it.
    pub fn close(mut self, icon: Icon) -> Self {
        self.close = Some(icon);
        self
    }

    /// How long it stays, instead of the default.
    pub fn duration(mut self, duration: SnackbarDuration) -> Self {
        self.duration = Some(duration);
        self
    }

    fn stays(&self) -> SnackbarDuration {
        self.duration.unwrap_or(if self.action.is_some() {
            SnackbarDuration::Indefinite
        } else {
            SnackbarDuration::Short
        })
    }

    fn spoken(&self) -> String {
        match &self.action {
            Some((label, _)) => format!("{}, {label}", self.message),
            None => self.message.to_string(),
        }
    }
}

type Announce = Rc<dyn Fn(&str, &mut App)>;

/// Shows the snackbars of an app one after the other. An entity: it owns the queue and
/// the timer.
pub struct SnackbarHost {
    id: ElementId,
    announce: Announce,
    queue: VecDeque<Rc<Snackbar>>,
    /// Which message is shown, so that a late press does not dismiss the next one.
    shown: u64,
    timer: Option<Task<()>>,
    /// How wide the snackbar was laid out last.
    width: Option<Pixels>,
}

impl SnackbarHost {
    /// Say the messages with `announce` instead of [`gpui_pocket::announce`]; it is not
    /// to update this host.
    pub fn announce_with(mut self, announce: impl Fn(&str, &mut App) + 'static) -> Self {
        self.announce = Rc::new(announce);
        self
    }

    /// A host that says its messages through [`gpui_pocket::announce`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            announce: Rc::new(|text, _| gpui_pocket::announce(text)),
            queue: VecDeque::new(),
            shown: 0,
            timer: None,
            width: None,
        }
    }

    /// Show `snackbar` now, or after those that wait.
    pub fn show(&mut self, snackbar: Snackbar, cx: &mut Context<Self>) {
        self.queue.push_back(Rc::new(snackbar));
        if self.queue.len() == 1 {
            self.present(cx);
        }
    }

    /// Remove the message on screen and show the next.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        if self.queue.pop_front().is_some() {
            self.present(cx);
        }
    }

    /// The message on screen.
    pub fn message(&self) -> Option<&SharedString> {
        self.queue.front().map(|snackbar| &snackbar.message)
    }

    fn present(&mut self, cx: &mut Context<Self>) {
        self.shown = self.shown.wrapping_add(1);
        self.timer = None;
        cx.notify();
        let Some(snackbar) = self.queue.front() else {
            return;
        };
        self.timer = snackbar.stays().time().map(|time| {
            cx.spawn(async move |host, app| {
                app.background_executor().timer(time).await;
                // The host may be gone with its window.
                host.update(app, Self::dismiss).ok();
            })
        });
        (self.announce.clone())(&snackbar.spoken(), cx);
    }
}

/// Whether the message of `snackbar` and its buttons go on one line `width` wide. One
/// without an action is left to wrap beside its close button.
#[expect(clippy::arithmetic_side_effects, reason = "lengths in floats")]
fn fits(snackbar: &Snackbar, text: ButtonText, width: Pixels, window: &Window) -> bool {
    let Some((label, _)) = &snackbar.action else {
        return true;
    };
    let message = snackbar
        .message
        .lines()
        .map(|line| line_width(line, TEXT.0, FontWeight::NORMAL, window))
        .fold(px(MESSAGE_WIDTH), Pixels::max);
    let label = line_width(label, text.size(), text.weight, window);
    let action = (label + px(2.0 * ACTION_PADDING + INSET)).max(px(TARGET));
    let close = snackbar.close.as_ref().map_or(px(0.0), |_| px(TARGET));
    message + action + close + px(SIDE + BUTTON_SIDE) <= width
}

/// Notes how wide the snackbar is laid out, and draws again when that changed.
fn measure(host: Entity<SnackbarHost>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let width = bounds.size.width;
            if host.read(cx).width != Some(width) {
                window.defer(cx, move |_, app| {
                    host.update(app, |this, context| {
                        this.width = Some(width);
                        context.notify();
                    });
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

fn message(text: SharedString, color: Hsla) -> Div {
    div()
        .debug_selector(|| "snackbar-message".into())
        .text_size(rems(TEXT.0))
        .line_height(rems(TEXT.1))
        .text_color(color)
        .child(text)
}

/// The message beside its buttons, or over them when `stacked`.
fn content(
    bar: Stateful<Div>,
    text: SharedString,
    buttons: [Option<Stateful<Div>>; 2],
    stacked: bool,
    colors: &Colors,
) -> Stateful<Div> {
    let text = message(text, colors.inverse_on_surface);
    let buttons = buttons.into_iter().flatten();
    if !stacked {
        return bar
            .flex_wrap()
            .items_center()
            .justify_end()
            .child(text.flex_1().min_w(px(MESSAGE_WIDTH)).py(px(PADDING_Y)))
            .children(buttons);
    }
    // No padding under the message: the targets have room of their own.
    bar.flex_col()
        .child(text.pt(px(PADDING_Y)).pr(px(SIDE - BUTTON_SIDE)))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .children(buttons),
        )
}

/// Dismisses the message numbered `shown`, if it is still the one on screen.
fn dismiss_shown(host: &Entity<SnackbarHost>, shown: u64, cx: &mut App) {
    host.update(cx, |this, context| {
        if this.shown == shown {
            this.dismiss(context);
        }
    });
}

fn action(
    label: SharedString,
    on_click: OnClick,
    text: ButtonText,
    colors: &Colors,
) -> Stateful<Div> {
    let content = colors.inverse_primary;
    let drawn = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .min_w_0()
        .min_h(px(CONTAINER))
        .px(px(ACTION_PADDING))
        .rounded_full()
        .child(state_layer(content))
        .child(
            div()
                .min_w_0()
                .text_size(rems(text.size()))
                .line_height(rems(text.line()))
                .font_weight(text.weight)
                .text_color(content)
                .child(label.clone()),
        );
    pressable(
        "snackbar-action",
        Role::Button,
        label,
        false,
        content,
        Some(on_click),
    )
    .child(drawn)
}

fn close(icon: &Icon, on_click: OnClick, ring: Hsla, content: Hsla) -> Stateful<Div> {
    let drawn = div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(CONTAINER))
        .rounded_full()
        .child(state_layer(content))
        .child(glyph(icon.path().clone(), content, None));
    pressable(
        "snackbar-close",
        Role::Button,
        icon.label().clone(),
        false,
        ring,
        Some(on_click),
    )
    .child(drawn)
}

impl Render for SnackbarHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(snackbar) = self.queue.front().cloned() else {
            return div().into_any_element();
        };
        let colors = Theme::colors(window, cx);
        let (host, shown) = (cx.entity(), self.shown);
        let action = snackbar.action.clone().map(|(label, on_click)| {
            let owner = host.clone();
            let pressed: OnClick = Rc::new(move |event, pressed_in, app| {
                on_click(event, pressed_in, app);
                dismiss_shown(&owner, shown, app);
            });
            action(label, pressed, Theme::text(cx).button, &colors)
        });
        let close = snackbar.close.as_ref().map(|icon| {
            let on_click: OnClick = Rc::new(move |_, _, app| dismiss_shown(&host, shown, app));
            close(
                icon,
                on_click,
                colors.inverse_primary,
                colors.inverse_on_surface,
            )
        });
        let buttons = action.is_some() || close.is_some();
        let width = self
            .width
            .unwrap_or_else(|| window.viewport_size().width.min(px(MAX_WIDTH)));
        let stacked = !fits(&snackbar, Theme::text(cx).button, width, window);
        let selector = self.id.clone();

        let bar = div()
            .id(self.id.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::Status)
            .aria_label(snackbar.message.clone())
            .occlude()
            .relative()
            .flex()
            .w_full()
            .max_w(px(MAX_WIDTH))
            .min_h(px(HEIGHT))
            .pl(px(SIDE))
            .pr(px(if buttons { BUTTON_SIDE } else { SIDE }))
            .rounded(px(Theme::shapes(cx).snackbar))
            .bg(colors.inverse_surface)
            .shadow_md()
            .child(measure(cx.entity()));
        content(
            bar,
            snackbar.message.clone(),
            [action, close],
            stacked,
            &colors,
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests;
