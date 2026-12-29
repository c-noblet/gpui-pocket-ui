// Modified by the shared fork (c-noblet/gpui-mobile).

//! The gallery's router: an index and one screen per group of Components.

pub mod buttons;
pub mod chips;
pub mod dialogs;
pub mod feedback;
pub mod form;
pub mod glass;
pub mod lists;
pub mod menus;
pub mod navigation;
pub mod selection;
pub mod shared;

use gpui::accesskit::Role;
use gpui::{Context, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px, rgb};
use gpui_pocket::{StatusBarContentStyle, SystemChromeStyle, set_system_chrome};
use gpui_pocket_ui::material::{MaterialTheme, TopAppBar};

/// All screens of the gallery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(missing_docs, reason = "one variant per page, named by `title`")]
pub enum Screen {
    #[default]
    Index,
    Buttons,
    Chips,
    Selection,
    Menus,
    Navigation,
    Lists,
    Dialogs,
    Feedback,
    Shared,
    Glass,
    Form,
}

impl Screen {
    const PAGES: [Screen; 11] = [
        Screen::Buttons,
        Screen::Chips,
        Screen::Selection,
        Screen::Menus,
        Screen::Navigation,
        Screen::Lists,
        Screen::Dialogs,
        Screen::Feedback,
        Screen::Shared,
        Screen::Glass,
        Screen::Form,
    ];

    /// Title shown in the app bar and on the index.
    pub fn title(self) -> &'static str {
        match self {
            Screen::Index => "Pocket UI",
            Screen::Buttons => "Buttons",
            Screen::Chips => "Chips",
            Screen::Selection => "Selection controls",
            Screen::Menus => "Menus and search",
            Screen::Navigation => "Navigation",
            Screen::Lists => "Lists and cards",
            Screen::Dialogs => "Dialogs and sheets",
            Screen::Feedback => "Progress and snackbar",
            Screen::Shared => "Shared",
            Screen::Glass => "Glass",
            Screen::Form => "Form",
        }
    }
}

// ── Colour palette ───────────────────────────────────────────────────────────

#[expect(missing_docs, reason = "baseline")]
pub const SUBTEXT: u32 = 0xC4C6D0;
#[expect(missing_docs, reason = "baseline")]
pub const LIGHT_SUBTEXT: u32 = 0x44474F;

// ── Safe area ────────────────────────────────────────────────────────────────

/// Safe area insets in logical pixels.
///
/// These represent the areas occupied by system UI (status bar, navigation
/// bar, camera notch) that the app content should pad around.
#[derive(Debug, Clone, Copy, Default)]
#[expect(missing_docs, reason = "baseline")]
pub struct SafeArea {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

// ── Router ───────────────────────────────────────────────────────────────────

/// Top-level view: it owns the current screen and the theme.
pub struct Router {
    current_screen: Screen,
    /// Light or dark, toggled on the index.
    pub dark_mode: bool,
    safe_area: SafeArea,
}

impl Router {
    #[expect(clippy::new_without_default, missing_docs, reason = "baseline")]
    pub fn new() -> Self {
        Self {
            current_screen: Screen::Index,
            dark_mode: true,
            safe_area: Self::query_safe_area(),
        }
    }

    /// Query the safe area insets from the platform.
    ///
    /// On Android, reads insets from the global `AndroidPlatform` via
    /// `jni`.  On iOS, safe area insets are managed by UIKit and
    /// will be queried once the iOS platform integration exposes them.
    ///
    /// Returns logical-pixel insets if available, otherwise zeros (no padding).
    fn query_safe_area() -> SafeArea {
        #[cfg(target_os = "android")]
        {
            use gpui_pocket::android::jni;
            if let Some(platform) = jni::platform() {
                if let Some(win) = platform.primary_window() {
                    let insets = win.safe_area_insets_logical();
                    log::info!(
                        "Router: safe area insets (logical px): top={:.1} bottom={:.1} left={:.1} right={:.1}",
                        insets.top,
                        insets.bottom,
                        insets.left,
                        insets.right,
                    );
                    return SafeArea {
                        top: insets.top,
                        bottom: insets.bottom,
                        left: insets.left,
                        right: insets.right,
                    };
                }
            }
        }

        #[cfg(target_os = "ios")]
        {
            let (top, bottom, left, right) = gpui_pocket::safe_area_insets();
            if top > 0.0 || bottom > 0.0 {
                return SafeArea {
                    top,
                    bottom,
                    left,
                    right,
                };
            }
            // Fallback for before the window is ready
            return SafeArea {
                top: 59.0,
                bottom: 34.0,
                left: 0.0,
                right: 0.0,
            };
        }

        #[allow(unreachable_code, reason = "baseline")]
        SafeArea::default()
    }

    fn show(&mut self, screen: Screen, cx: &mut Context<Self>) {
        form::dismiss_form_keyboard();
        self.current_screen = screen;
        cx.notify();
    }

    fn render_app_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.current_screen.title();
        let theme = MaterialTheme::from_appearance(self.dark_mode);

        if self.current_screen == Screen::Index {
            return TopAppBar::center_aligned(title, theme);
        }

        TopAppBar::small(title, theme).leading_icon(
            "←",
            cx.listener(|this, _, _, cx| this.show(Screen::Index, cx)),
        )
    }

    fn render_index(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme_label = if self.dark_mode {
            "Light theme"
        } else {
            "Dark theme"
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .children(Screen::PAGES.map(|screen| {
                index_row(screen.title())
                    .on_click(cx.listener(move |this, _, _, cx| this.show(screen, cx)))
            }))
            .child(
                index_row(theme_label).on_click(cx.listener(|this, _, _, cx| {
                    this.dark_mode = !this.dark_mode;
                    cx.notify();
                })),
            )
    }
}

fn index_row(label: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(label))
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .items_center()
        .min_h(px(48.0))
        .px_4()
        .rounded_lg()
        .border_1()
        .child(label)
}

impl Router {
    fn render_page(&self, theme: MaterialTheme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let dark = self.dark_mode;
        match self.current_screen {
            Screen::Index => self.render_index(cx).into_any_element(),
            Screen::Buttons => buttons::render(theme).into_any_element(),
            Screen::Chips => chips::render(theme).into_any_element(),
            Screen::Selection => selection::render(theme).into_any_element(),
            Screen::Menus => menus::render(theme).into_any_element(),
            Screen::Navigation => navigation::render(theme, dark).into_any_element(),
            Screen::Lists => lists::render(theme).into_any_element(),
            Screen::Dialogs => dialogs::render(theme, dark).into_any_element(),
            Screen::Feedback => feedback::render(theme, dark).into_any_element(),
            Screen::Shared => shared::render(theme, dark).into_any_element(),
            Screen::Glass => glass::render(theme, dark).into_any_element(),
            Screen::Form => form::render(self, cx).into_any_element(),
        }
    }
}

impl Render for Router {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = MaterialTheme::from_appearance(self.dark_mode);
        let chrome = SystemChromeStyle {
            status_bar_color: Some(theme.surface),
            status_bar_style: if self.dark_mode {
                StatusBarContentStyle::Light
            } else {
                StatusBarContentStyle::Dark
            },
            navigation_bar_color: Some(theme.surface),
        };
        set_system_chrome(&chrome);

        let content = self.render_page(theme, cx);

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme.surface))
            .text_color(rgb(theme.on_surface))
            .child(div().w_full().h(px(self.safe_area.top)))
            .child(self.render_app_bar(cx))
            .child(
                div()
                    .id(("screen", self.current_screen as usize))
                    .flex_1()
                    .overflow_y_scroll()
                    // Dismiss the keyboard on a tap outside the text fields.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _: &MouseDownEvent, _, cx| {
                            if form::has_focused_field() {
                                form::dismiss_form_keyboard();
                                cx.notify();
                            }
                        }),
                    )
                    .child(content),
            )
            .child(div().w_full().h(px(self.safe_area.bottom)))
    }
}
