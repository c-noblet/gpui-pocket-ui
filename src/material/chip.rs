// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! Material Design 3 Chips.
use gpui::{Hsla, MouseButton, MouseDownEvent, Stateful, Window, div, prelude::*, px, rgb};

use super::list_tile::ClickHandler;
use super::theme::{MaterialTheme, TRANSPARENT, color};

// ═══════════════════════════════════════════════════════════════════════════════
//  Chip variants
// ═══════════════════════════════════════════════════════════════════════════════

/// The type of a Material Design 3 chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChipType {
    /// Assist chip — helps the user complete a task (e.g. "Add to calendar").
    #[default]
    Assist,
    /// Filter chip — narrows content selection (toggleable, has check when selected).
    Filter,
    /// Input chip — represents a user-provided piece of information (e.g. a tag).
    /// Has a close/remove button.
    Input,
    /// Suggestion chip — a dynamically generated shortcut or recommendation.
    Suggestion,
}

/// A Material Design 3 **Chip**.
///
/// Chips are compact elements that represent an input, attribute, or action.
/// MD3 defines four chip types:
///
/// - **Assist** — guides the user toward a related action
/// - **Filter** — narrows content using tags (toggleable)
/// - **Input** — represents user input (tag, contact, etc.), removable
/// - **Suggestion** — dynamically generated shortcuts
///
/// # Layout
///
/// ```text
/// ┌───────────────────────┐
/// │  🎵  Music          ✕ │  ← Input chip with icon and close button
/// └───────────────────────┘
///
/// ┌──────────────────┐
/// │  ✓ Nearby        │  ← Filter chip (selected)
/// └──────────────────┘
/// ```
///
/// # Examples
///
/// ```rust,ignore
/// use gpui_pocket_ui::material::chip::{Chip, ChipType};
/// use gpui_pocket_ui::material::theme::MaterialTheme;
///
/// let theme = MaterialTheme::dark();
///
/// // Assist chip
/// let assist = Chip::new("Add to calendar", theme)
///     .chip_type(ChipType::Assist)
///     .icon("📅")
///     .on_click(|_, _, _| {});
///
/// // Filter chip (toggleable)
/// let filter = Chip::new("Nearby", theme)
///     .chip_type(ChipType::Filter)
///     .selected(true)
///     .on_click(|_, _, _| {});
///
/// // Input chip with remove
/// let input = Chip::new("John Doe", theme)
///     .chip_type(ChipType::Input)
///     .icon("👤")
///     .on_remove(|_, _, _| {});
///
/// // Suggestion chip
/// let suggestion = Chip::new("Try this", theme)
///     .chip_type(ChipType::Suggestion)
///     .on_click(|_, _, _| {});
/// ```
pub struct Chip {
    theme: MaterialTheme,
    chip_type: ChipType,
    label: String,
    icon: Option<String>,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_remove: Option<ClickHandler>,
    id: Option<gpui::ElementId>,
    elevated: bool,
}

impl Chip {
    /// Create a new chip with the given label.
    pub fn new(label: impl Into<String>, theme: MaterialTheme) -> Self {
        Self {
            theme,
            chip_type: ChipType::Assist,
            label: label.into(),
            icon: None,
            selected: false,
            disabled: false,
            on_click: None,
            on_remove: None,
            id: None,
            elevated: false,
        }
    }

    /// Set the chip type.
    pub fn chip_type(mut self, chip_type: ChipType) -> Self {
        self.chip_type = chip_type;
        self
    }

    /// Set a leading icon.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Set the selected state (relevant for Filter and Input chips).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Mark as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the main click handler (tap on the chip body).
    pub fn on_click(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Set the remove handler (only visible on Input chips).
    pub fn on_remove(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_remove = Some(Box::new(handler));
        self
    }

    /// Set an explicit element ID.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Use the elevated style (shadow/border for extra emphasis).
    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }
}

impl IntoElement for Chip {
    type Element = <Stateful<gpui::Div> as IntoElement>::Element;

    #[expect(clippy::too_many_lines, reason = "baseline")]
    fn into_element(self) -> Self::Element {
        let t = self.theme;

        // Determine colors based on type and selection state (all Hsla for type consistency)
        let (bg, border, fg): (Hsla, Hsla, Hsla) = if self.disabled {
            (
                TRANSPARENT,
                gpui::hsla(0.0, 0.0, 0.5, 0.12),
                gpui::hsla(0.0, 0.0, 0.5, 0.38),
            )
        } else if self.selected {
            (
                color(t.secondary_container),
                color(t.secondary_container), // no border when selected
                color(t.on_secondary_container),
            )
        } else {
            (TRANSPARENT, color(t.outline), color(t.on_surface_variant))
        };

        let elem_id = self
            .id
            .unwrap_or_else(|| gpui::ElementId::Name("chip".into()));

        let mut chip = div()
            .id(elem_id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .h(px(32.0))
            .rounded(px(8.0))
            .text_sm()
            .cursor_pointer();

        // Background
        if self.selected || self.elevated {
            chip = chip.bg(bg);
        }

        // Border (not when selected/filled)
        if !self.selected {
            chip = chip.border_1().border_color(border);
        }

        // Elevated style (shadow simulation)
        if self.elevated && !self.selected {
            chip = chip
                .bg(rgb(t.surface_container_low))
                .border_1()
                .border_color(gpui::hsla(0.0, 0.0, 0.0, 0.08));
        }

        // Disabled opacity
        if self.disabled {
            chip = chip.opacity(0.38);
        }

        // Text color
        chip = chip.text_color(fg);

        // Padding — depends on whether there is a leading icon and/or trailing remove
        let has_icon = self.icon.is_some();
        let has_remove = self.on_remove.is_some() && self.chip_type == ChipType::Input;
        let show_check = self.selected && self.chip_type == ChipType::Filter;

        if has_icon || show_check {
            chip = chip.pl(px(8.0));
        } else {
            chip = chip.pl(px(16.0));
        }

        if has_remove {
            chip = chip.pr(px(8.0));
        } else {
            chip = chip.pr(px(16.0));
        }

        // Leading check mark (Filter chips when selected)
        if show_check {
            chip = chip.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(18.0))
                    .text_size(px(14.0))
                    .child("✓"),
            );
        }

        // Leading icon
        if let Some(icon_text) = self.icon {
            chip = chip.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(18.0))
                    .text_size(px(16.0))
                    .child(icon_text),
            );
        }

        // Label
        chip = chip.child(self.label);

        // Trailing remove button (Input chips only)
        if has_remove {
            let mut remove_btn = div()
                .id("chip-remove")
                .flex()
                .items_center()
                .justify_center()
                .size(px(18.0))
                .rounded_full()
                .text_size(px(12.0))
                .text_color(rgb(t.on_surface_variant))
                .cursor_pointer()
                .child("✕");

            if let Some(handler) = self.on_remove {
                remove_btn = remove_btn.on_mouse_down(MouseButton::Left, handler);
            }

            chip = chip.child(remove_btn);
        }

        // Main click handler
        if let Some(handler) = self.on_click {
            if !self.disabled {
                chip = chip.on_mouse_down(MouseButton::Left, handler);
            }
        }

        chip.into_element()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
//  Legacy chip compatibility
// ═══════════════════════════════════════════════════════════════════════════════

/// Legacy helper: renders a single chip (static, limited interactivity).
///
/// Prefer [`Chip`] for interactive use.
pub fn chip(
    label: &str,
    selected: bool,
    outline: u32,
    on_surface: u32,
    selected_bg: u32,
) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .h(px(32.0))
        .px_3()
        .rounded(px(8.0))
        .when(selected, |d| d.bg(rgb(selected_bg)))
        .when(!selected, |d| d.border_1().border_color(rgb(outline)))
        .text_sm()
        .text_color(rgb(on_surface))
        .child(label.to_string())
}

/// Legacy composite showcase — assist and filter chips.
///
/// Prefer using [`Chip`] with explicit types for new code.
pub fn chips(dark: bool) -> impl IntoElement {
    let outline = if dark { 0x938f99_u32 } else { 0x79747e };
    let on_surface = if dark { 0xe6e1e5_u32 } else { 0x1c1b1f };
    let selected_bg = if dark { 0x4a4458_u32 } else { 0xe8def8 };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(chip("🎵 Music", false, outline, on_surface, selected_bg))
                .child(chip("📸 Photos", true, outline, on_surface, selected_bg))
                .child(chip("🎬 Videos", false, outline, on_surface, selected_bg))
                .child(chip("📄 Docs", false, outline, on_surface, selected_bg)),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(chip("✓ Nearby", true, outline, on_surface, selected_bg))
                .child(chip("Open Now", false, outline, on_surface, selected_bg))
                .child(chip("✓ 4+ Stars", true, outline, on_surface, selected_bg))
                .child(chip("Free WiFi", false, outline, on_surface, selected_bg)),
        )
}
