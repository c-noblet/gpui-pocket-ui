// Modified by the shared fork (c-noblet/gpui-mobile).

//! The gallery's router: an index and one screen per group of Components.
//!
//! Back returns to the index. Every page also opens from a link, so that a script
//! can go straight to it:
//! `am start -S -a android.intent.action.VIEW -d pocketui://buttons <package>/io.github.c_noblet.gpui_pocket.GpuiActivity`

pub mod buttons;
pub mod chips;
pub mod content;
pub mod diagrams;
pub mod dialogs;
pub mod drawer;
pub mod feedback;
pub mod fields;
pub mod form;
pub mod formulas;
pub mod glass;
pub mod inputs;
pub mod lists;
pub mod long_list;
pub mod markdown;
pub mod menus;
pub mod navigation;
pub mod overlays;
pub mod readings;
pub mod rows;
pub mod selection;
pub mod shared;
pub mod tooltips;

use crate::common;

use gpui::{
    App, Context, Edges, Entity, FocusHandle, FontWeight, Hsla, KeyBinding, Pixels, Window,
    actions, div, prelude::*, px,
};
use gpui_pocket::{StatusBarContentStyle, SystemChromeStyle, set_system_chrome};
use gpui_pocket_ui::icon::{ARROW_BACK, Icon};
use gpui_pocket_ui::material::{
    Button, Dialog, Markdown, ScrollPage, SnackbarHost, TopAppBar, TopAppBarVariant, Variant,
};
use gpui_pocket_ui::overlay::{OverlayHost, OverlayState};
use gpui_pocket_ui::theme::{
    Appearance, Borders, ButtonText, Colors, DialogTitle, Roles, Shapes, Theme,
};

actions!(
    gallery,
    [
        /// Return to the index.
        Back
    ]
);

/// The key context of the page under any overlay.
const CONTEXT: &str = "Gallery";
/// The scheme of the links that open a page.
const SCHEME: &str = "pocketui://";
/// The size of one rem at 100 % text.
const REM: f32 = 16.0;

/// Back and escape return to the index; on the index the system handles Back.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("back", Back, Some(CONTEXT)),
        KeyBinding::new("escape", Back, Some(CONTEXT)),
    ]);
}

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
    Fields,
    Drawer,
    Tooltips,
    Markdown,
    Readings,
    Formulas,
    Diagrams,
    LongList,
    Rows,
    Content,
    Select,
    Autocomplete,
    NumberStepper,
    DatePicker,
    TimeInput,
    CodeInput,
    Rating,
    FlowStepper,
    ButtonGroup,
    FabMenu,
    Toolbar,
}

impl Screen {
    const PAGES: [Screen; 32] = [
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
        Screen::Fields,
        Screen::Drawer,
        Screen::Tooltips,
        Screen::Markdown,
        Screen::Readings,
        Screen::Formulas,
        Screen::Diagrams,
        Screen::LongList,
        Screen::Rows,
        Screen::Content,
        Screen::Select,
        Screen::Autocomplete,
        Screen::NumberStepper,
        Screen::DatePicker,
        Screen::TimeInput,
        Screen::CodeInput,
        Screen::Rating,
        Screen::FlowStepper,
        Screen::ButtonGroup,
        Screen::FabMenu,
        Screen::Toolbar,
    ];

    /// Title shown in the app bar and on the index.
    pub fn title(self) -> &'static str {
        match self {
            Screen::Index => "Pocket UI",
            Screen::Buttons => "Buttons",
            Screen::Chips => "Chips",
            Screen::Selection => "Selection controls",
            Screen::Menus => "Menus and search view",
            Screen::Navigation => "Navigation",
            Screen::Lists => "Lists and cards",
            Screen::Dialogs => "Dialogs and sheets",
            Screen::Feedback => "Progress and snackbar",
            Screen::Shared => "Shared",
            Screen::Glass => "Glass",
            Screen::Form => "Form",
            Screen::Fields => "Text fields and search",
            Screen::Drawer => "Navigation drawer",
            Screen::Tooltips => "Tooltips",
            Screen::Markdown => "Markdown",
            Screen::Readings => "Readings",
            Screen::Formulas => "Formulas",
            Screen::Diagrams => "Diagrams",
            Screen::LongList => "Long list",
            Screen::Rows => "Rows",
            Screen::Content => "Content",
            Screen::Select => "Select",
            Screen::Autocomplete => "Autocomplete",
            Screen::NumberStepper => "Number stepper",
            Screen::DatePicker => "Date picker",
            Screen::TimeInput => "Time input",
            Screen::CodeInput => "Code entry",
            Screen::Rating => "Rating",
            Screen::FlowStepper => "Flow steps",
            Screen::ButtonGroup => "Button groups",
            Screen::FabMenu => "FAB menu",
            Screen::Toolbar => "Toolbar",
        }
    }

    /// The name of the page in its link.
    pub fn slug(self) -> &'static str {
        match self {
            Screen::Index => "index",
            Screen::Buttons => "buttons",
            Screen::Chips => "chips",
            Screen::Selection => "selection",
            Screen::Menus => "menus",
            Screen::Navigation => "navigation",
            Screen::Lists => "lists",
            Screen::Dialogs => "dialogs",
            Screen::Feedback => "feedback",
            Screen::Shared => "shared",
            Screen::Glass => "glass",
            Screen::Form => "form",
            Screen::Fields => "fields",
            Screen::Drawer => "drawer",
            Screen::Tooltips => "tooltips",
            Screen::Markdown => "markdown",
            Screen::Readings => "readings",
            Screen::Formulas => "formulas",
            Screen::Diagrams => "diagrams",
            Screen::LongList => "long-list",
            Screen::Rows => "rows",
            Screen::Content => "content",
            Screen::Select => "select",
            Screen::Autocomplete => "autocomplete",
            Screen::NumberStepper => "number-stepper",
            Screen::DatePicker => "date",
            Screen::TimeInput => "time",
            Screen::CodeInput => "code",
            Screen::Rating => "rating",
            Screen::FlowStepper => "steps",
            Screen::ButtonGroup => "button-groups",
            Screen::FabMenu => "fab-menu",
            Screen::Toolbar => "toolbar",
        }
    }

    /// The page a `pocketui://` link names.
    pub fn from_link(link: &str) -> Option<Self> {
        let name = link.strip_prefix(SCHEME)?.trim_end_matches('/');
        Self::PAGES.into_iter().find(|page| page.slug() == name)
    }
}

// ── Colour palette ───────────────────────────────────────────────────────────

#[expect(missing_docs, reason = "baseline")]
pub const SUBTEXT: u32 = 0xC4C6D0;
#[expect(missing_docs, reason = "baseline")]
pub const LIGHT_SUBTEXT: u32 = 0x44474F;

/// The corners of the "Rounded 12" setting.
const ROUNDED: Shapes = Shapes {
    button: 12.0,
    icon_button: 12.0,
    field: 12.0,
    search_bar: 12.0,
    card: 12.0,
    dialog: 12.0,
    menu: 12.0,
    sheet: 12.0,
    chip: 12.0,
    snackbar: 12.0,
};

/// The labels of the "Large labels" setting.
fn large_labels() -> ButtonText {
    ButtonText {
        size: 16.0,
        line: 24.0,
        weight: FontWeight::SEMIBOLD,
        ..ButtonText::default()
    }
}

/// The title of the "Small titles" setting.
fn small_title() -> DialogTitle {
    DialogTitle {
        size: 18.0,
        line: 24.0,
        weight: FontWeight::SEMIBOLD,
    }
}

/// The borders of the "Borders" setting.
fn outlined() -> Borders {
    let role: fn(&Colors) -> Hsla = |colors| colors.outline_variant;
    Borders {
        menu: Some(role),
        dialog: Some(role),
    }
}

/// The light scheme of the "White surfaces" setting: menus and dialogs of the white of
/// cards, where only a shadow separates them.
fn white_surfaces() -> Colors {
    let light = Colors::light();
    Colors {
        surface_container: light.surface_container_lowest,
        surface_container_high: light.surface_container_lowest,
        ..light
    }
}

/// One button of the index that changes the theme: its id, its label and the change.
type Setting = (&'static str, &'static str, fn(&mut Theme));

/// Whether the outlines and icons have the roles of Material.
fn material_roles(theme: Theme) -> bool {
    let roles = Roles::default();
    theme == Theme { roles, ..theme }
}

fn no_borders(theme: Theme) -> bool {
    theme.borders.menu.is_none() && theme.borders.dialog.is_none()
}

/// The setting for the roles of outlines and icons.
fn role_setting(cx: &App) -> Setting {
    let label = if material_roles(Theme::get(cx)) {
        "Coloured outlines and icons"
    } else {
        "Material outlines and icons"
    };
    let toggle: fn(&mut Theme) = |theme| {
        theme.roles = if material_roles(*theme) {
            Roles {
                field_outline: |colors| colors.primary,
                field_line: |colors| colors.primary,
                icon: |colors| colors.primary,
            }
        } else {
            Roles::default()
        };
    };
    ("roles", label, toggle)
}

/// The settings for the menus and dialogs.
fn surface_settings(cx: &App) -> [Setting; 3] {
    let borders = if no_borders(Theme::get(cx)) {
        "Borders"
    } else {
        "No borders"
    };
    let toggle_borders: fn(&mut Theme) = |theme| {
        theme.borders = if no_borders(*theme) {
            outlined()
        } else {
            Borders::default()
        };
    };
    let white = if Theme::get(cx).light == Colors::light() {
        "White surfaces"
    } else {
        "Material surfaces"
    };
    let toggle_white: fn(&mut Theme) = |theme| {
        theme.light = if theme.light == Colors::light() {
            white_surfaces()
        } else {
            Colors::light()
        };
    };
    let actions = if Theme::get(cx).dialog_action_padding.is_none() {
        "Narrow dialog actions"
    } else {
        "Material dialog actions"
    };
    let toggle_actions: fn(&mut Theme) = |theme| {
        theme.dialog_action_padding = theme.dialog_action_padding.is_none().then_some(12.0);
    };
    [
        ("actions", actions, toggle_actions),
        ("borders", borders, toggle_borders),
        ("white", white, toggle_white),
    ]
}

// ── Router ───────────────────────────────────────────────────────────────────

/// Top-level view: it owns the current screen and what the pages change.
pub struct Router {
    current_screen: Screen,
    /// Whether the window is dark, as last drawn.
    pub dark_mode: bool,
    large_text: bool,
    focus: FocusHandle,
    /// The dialog of the dialogs page, drawn at the root of the window.
    pub(crate) dialog: OverlayState,
    /// How the dialog was last closed.
    pub(crate) answer: Option<&'static str>,
    /// The toggle of the buttons page.
    pub(crate) favourite: bool,
    /// The snackbars of the app, drawn over the bottom of every page.
    pub(crate) snackbars: Entity<SnackbarHost>,
    /// The progress shown on the feedback page.
    pub(crate) done: f32,
    pub(crate) selection: selection::State,
    pub(crate) chips: chips::State,
    pub(crate) fields: fields::State,
    pub(crate) overlays: overlays::State,
    pub(crate) lists: lists::State,
    pub(crate) navigation: navigation::State,
    long_list: long_list::State,
    rows: rows::State,
    content: content::State,
    pub(crate) inputs: inputs::State,
    lesson: Entity<Markdown>,
    readings: Entity<Markdown>,
    formulas: Entity<Markdown>,
    diagrams: Entity<Markdown>,
}

impl Router {
    /// Start on `screen`, with the focus on the page so that Back reaches it.
    pub fn new(screen: Screen, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            current_screen: screen,
            dark_mode: Theme::get(cx).is_dark(window),
            large_text: false,
            focus,
            dialog: OverlayState::new(cx),
            answer: None,
            favourite: false,
            snackbars: cx.new(|_| SnackbarHost::new("snackbar")),
            done: 0.6,
            selection: selection::State::default(),
            chips: chips::State::default(),
            fields: fields::State::new(window, cx),
            overlays: overlays::State::new(cx),
            lists: lists::State::default(),
            navigation: navigation::State::default(),
            long_list: long_list::State::new(),
            rows: rows::State::default(),
            content: content::State::default(),
            inputs: inputs::State::new(window, cx),
            lesson: cx.new(|cx| Markdown::new("lesson", cx).with_text(markdown::LESSON)),
            readings: cx.new(|cx| Markdown::new("readings", cx).with_text(readings::LESSON)),
            formulas: cx.new(|cx| Markdown::new("formulas", cx).with_text(formulas::LESSON)),
            diagrams: cx.new(|cx| Markdown::new("diagrams", cx).with_text(diagrams::LESSON)),
        }
    }

    fn show(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        self.current_screen = screen;
        // The control that had the focus may be gone with its page.
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Switch between light and dark, whatever the system says.
    pub(crate) fn toggle_dark(&mut self, cx: &mut Context<Self>) {
        let mut theme = Theme::get(cx);
        theme.appearance = if self.dark_mode {
            Appearance::Light
        } else {
            Appearance::Dark
        };
        cx.set_global(theme);
        cx.notify();
    }

    /// Switch between the Material corners and [`ROUNDED`].
    fn toggle_shapes(&mut self, cx: &mut Context<Self>) {
        let mut theme = Theme::get(cx);
        theme.shapes = if theme.shapes == ROUNDED {
            Shapes::default()
        } else {
            ROUNDED
        };
        cx.set_global(theme);
        cx.notify();
    }

    /// Change the theme as an app would.
    fn change_theme(cx: &mut Context<Self>, change: fn(&mut Theme)) {
        let mut theme = Theme::get(cx);
        change(&mut theme);
        cx.set_global(theme);
        cx.notify();
    }

    /// The settings of the theme, one button each.
    fn theme_settings(cx: &mut Context<Self>) -> Vec<Button> {
        let labels = if Theme::text(cx).button == ButtonText::default() {
            "Large labels"
        } else {
            "Material labels"
        };
        let toggle_labels: fn(&mut Theme) = |theme| {
            theme.text.button = if theme.text.button == ButtonText::default() {
                large_labels()
            } else {
                ButtonText::default()
            };
        };
        let titles = if Theme::text(cx).dialog_title == DialogTitle::default() {
            "Small dialog titles"
        } else {
            "Material dialog titles"
        };
        let toggle_titles: fn(&mut Theme) = |theme| {
            theme.text.dialog_title = if theme.text.dialog_title == DialogTitle::default() {
                small_title()
            } else {
                DialogTitle::default()
            };
        };
        let settings = [
            ("labels", labels, toggle_labels),
            ("titles", titles, toggle_titles),
        ];
        settings
            .into_iter()
            .chain(surface_settings(cx))
            .chain([role_setting(cx)])
            .map(|(id, label, change)| {
                Button::new(id, label)
                    .variant(Variant::Tonal)
                    .on_click(cx.listener(move |_, _, _, cx| Self::change_theme(cx, change)))
            })
            .collect()
    }

    fn close_dialog(&mut self, answer: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog.close(window, cx);
        self.answer = Some(answer);
        cx.notify();
    }

    fn render_app_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = TopAppBar::new("app-bar", self.current_screen.title());

        if self.current_screen == Screen::Index {
            return bar.variant(TopAppBarVariant::CenterAligned);
        }

        bar.leading(
            Button::icon("back", Icon::new(ARROW_BACK, "Back"))
                .on_click(cx.listener(|this, _, window, cx| this.show(Screen::Index, window, cx))),
        )
    }

    fn render_index(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme_label = if self.dark_mode {
            "Light theme"
        } else {
            "Dark theme"
        };
        let text_label = if self.large_text {
            "Text 100 %"
        } else {
            "Text 200 %"
        };

        let shapes_label = if Theme::shapes(cx) == ROUNDED {
            "Material corners"
        } else {
            "Rounded 12"
        };

        common::column()
            .children(Screen::PAGES.map(|screen| {
                Button::new(screen.slug(), screen.title())
                    .variant(Variant::Outlined)
                    .on_click(cx.listener(move |this, _, window, cx| this.show(screen, window, cx)))
            }))
            .child(
                Button::new("theme", theme_label)
                    .variant(Variant::Tonal)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_dark(cx))),
            )
            .child(
                Button::new("shapes", shapes_label)
                    .variant(Variant::Tonal)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_shapes(cx))),
            )
            .children(Self::theme_settings(cx))
            .child(
                Button::new("text-size", text_label)
                    .variant(Variant::Tonal)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.large_text = !this.large_text;
                        cx.notify();
                    })),
            )
    }

    fn render_page(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let dark = self.dark_mode;
        match self.current_screen {
            Screen::Index => self.render_index(cx).into_any_element(),
            Screen::Buttons => buttons::render(self, cx).into_any_element(),
            Screen::Chips => chips::render(self, cx).into_any_element(),
            Screen::Selection => selection::render(self, cx).into_any_element(),
            Screen::Menus => menus::render(self, cx).into_any_element(),
            Screen::Navigation => navigation::render(self, cx).into_any_element(),
            Screen::Lists => lists::render(self, cx).into_any_element(),
            Screen::Dialogs => dialogs::render(self, cx).into_any_element(),
            Screen::Feedback => feedback::render(self, cx).into_any_element(),
            Screen::Shared => shared::render().into_any_element(),
            Screen::Glass => glass::render(dark).into_any_element(),
            Screen::Form => form::render(self, cx).into_any_element(),
            Screen::Fields => fields::render(&self.fields).into_any_element(),
            Screen::Drawer => drawer::render(self, cx).into_any_element(),
            Screen::Tooltips => tooltips::render(self, cx).into_any_element(),
            Screen::Markdown => markdown::render(&self.lesson).into_any_element(),
            Screen::Readings => readings::render(&self.readings).into_any_element(),
            Screen::Formulas => formulas::render(&self.formulas).into_any_element(),
            Screen::Diagrams => diagrams::render(&self.diagrams).into_any_element(),
            Screen::LongList => long_list::render(self, cx).into_any_element(),
            Screen::Rows => rows::render(self, cx).into_any_element(),
            Screen::Content => content::render(self, cx).into_any_element(),
            Screen::Select => inputs::select(self, cx).into_any_element(),
            Screen::Autocomplete => inputs::autocomplete(self, cx).into_any_element(),
            Screen::NumberStepper => inputs::numbers(self, cx).into_any_element(),
            Screen::DatePicker => inputs::date(self, cx).into_any_element(),
            Screen::TimeInput => inputs::time(self, cx).into_any_element(),
            Screen::CodeInput => inputs::code(self, cx).into_any_element(),
            Screen::Rating => inputs::rating(self, cx).into_any_element(),
            Screen::FlowStepper => inputs::steps(self, cx).into_any_element(),
            Screen::ButtonGroup => inputs::groups(self, cx).into_any_element(),
            Screen::FabMenu => inputs::fab_menu(self, cx).into_any_element(),
            Screen::Toolbar => inputs::toolbar(self, cx).into_any_element(),
        }
    }

    fn render_scroll(&self, content: gpui::AnyElement) -> impl IntoElement {
        // The long list scrolls itself.
        if self.current_screen == Screen::LongList {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(content)
                .into_any_element()
        } else {
            ScrollPage::new(("screen", self.current_screen as usize))
                .child(content)
                .into_any_element()
        }
    }

    fn dialog(&self, cx: &mut Context<Self>) -> Dialog<'_> {
        Dialog::new(
            &self.dialog,
            "Discard draft?",
            cx.listener(|this, _, window, cx| this.close_dialog("Dismissed", window, cx)),
        )
        .body("The text will be lost. This cannot be undone.")
        .dismiss(
            "Cancel",
            cx.listener(|this, _, window, cx| this.close_dialog("Cancelled", window, cx)),
        )
        .confirm(
            "Discard",
            cx.listener(|this, _, window, cx| this.close_dialog("Discarded", window, cx)),
        )
    }
}

/// What the system bars and cutouts cover.
fn safe_area(window: &Window) -> Edges<Pixels> {
    // gpui-pocket gives gpui no insets on iOS.
    #[cfg(target_os = "ios")]
    {
        let _ = window;
        let (top, bottom, left, right) = gpui_pocket::safe_area_insets();
        Edges {
            top: px(top),
            bottom: px(bottom),
            left: px(left),
            right: px(right),
        }
    }
    #[cfg(not(target_os = "ios"))]
    window.insets().safe_area
}

impl Render for Router {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.dark_mode = Theme::get(cx).is_dark(window);
        let scale = if self.large_text { 2.0 } else { 1.0 };
        window.set_rem_size(px(REM * scale));

        let colors = Theme::colors(window, cx);
        // The system bars take an RGB number.
        let bars = u32::from(colors.surface.to_rgb()) >> 8;
        set_system_chrome(&SystemChromeStyle {
            status_bar_color: Some(bars),
            status_bar_style: if self.dark_mode {
                StatusBarContentStyle::Light
            } else {
                StatusBarContentStyle::Dark
            },
            navigation_bar_color: Some(bars),
        });

        let content = self.render_page(cx);
        let insets = safe_area(window);
        let page = div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .when(self.current_screen != Screen::Index, |page| {
                page.on_action(cx.listener(|this, _: &Back, focused, app| {
                    this.show(Screen::Index, focused, app);
                }))
            })
            .flex()
            .relative()
            .flex_col()
            .size_full()
            .bg(colors.surface)
            .text_color(colors.on_surface)
            .pt(insets.top)
            // Keep clear of the keyboard too.
            .pb(insets.bottom.max(window.insets().ime.bottom))
            .child(self.render_app_bar(cx))
            .child(self.render_scroll(content))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(insets.bottom.max(window.insets().ime.bottom))
                    .flex()
                    .justify_center()
                    .px_3()
                    .pb_3()
                    .child(self.snackbars.clone()),
            );

        let host = OverlayHost::new(page).overlay(self.dialog(cx));
        let host = inputs::host(host, &self.inputs, cx);
        overlays::host(host, &self.overlays, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Keystroke, TestAppContext};

    #[gpui::test]
    fn back_closes_the_dialog_then_returns_to_the_index(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_pocket_ui::init(Theme::default(), cx);
            bind_keys(cx);
        });
        let (router, cx) =
            cx.add_window_view(|window, cx| Router::new(Screen::Dialogs, window, cx));
        cx.update(|window, cx| {
            window.activate_window();
            router.update(cx, |this, cx| {
                this.dialog.open(window, cx);
                cx.notify();
            });
        });
        cx.run_until_parked();
        let back = |visual: &mut gpui::VisualTestContext| {
            visual.update(|window, app| {
                window.dispatch_keystroke(Keystroke::parse("back").unwrap(), app)
            })
        };

        assert!(back(cx));
        router.read_with(cx, |this, _| {
            assert!(!this.dialog.is_open());
            assert_eq!(this.current_screen, Screen::Dialogs);
        });
        assert!(back(cx));
        router.read_with(cx, |this, _| assert_eq!(this.current_screen, Screen::Index));
        // Nothing takes it on the index: the system leaves the app.
        cx.run_until_parked();
        back(cx);
        assert!(!cx.update(|window, app| window.is_action_available(&Back, app)));
    }

    #[gpui::test]
    fn the_fields_page_draws(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_pocket_ui::init(Theme::default(), cx));
        let (_, cx) = cx.add_window_view(|window, cx| Router::new(Screen::Fields, window, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("field-read-only").is_some());
    }

    #[gpui::test]
    fn the_overlays_draw(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_pocket_ui::init(Theme::default(), cx));
        let (router, cx) = cx.add_window_view(|window, cx| Router::new(Screen::Menus, window, cx));
        let picks: [overlays::Pick; 8] = [
            |s| &mut s.menu,
            |s| &mut s.account,
            |s| &mut s.event,
            |s| &mut s.share,
            |s| &mut s.places,
            |s| &mut s.drawer,
            |s| &mut s.tip,
            |s| &mut s.search,
        ];
        for pick in picks {
            cx.update(|window, app| {
                router.update(app, |this, ctx| {
                    pick(&mut this.overlays).open(window, ctx);
                    ctx.notify();
                });
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds("overlay-panel").is_some());
            cx.update(|window, app| {
                router.update(app, |this, ctx| {
                    pick(&mut this.overlays).close(window, ctx);
                    ctx.notify();
                });
            });
        }
    }

    #[gpui::test]
    fn every_page_draws(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_pocket_ui::init(Theme::default(), cx));
        let (router, cx) = cx.add_window_view(|window, cx| Router::new(Screen::Index, window, cx));
        for page in Screen::PAGES {
            cx.update(|window, app| {
                router.update(app, |this, ctx| this.show(page, window, ctx));
            });
            cx.run_until_parked();
        }
    }

    #[test]
    fn every_page_has_a_link() {
        for page in Screen::PAGES {
            let link = format!("{SCHEME}{}", page.slug());
            assert_eq!(Screen::from_link(&link), Some(page));
        }
        assert_eq!(Screen::from_link("pocketui://nothing"), None);
        assert_eq!(Screen::from_link("https://buttons"), None);
    }
}
