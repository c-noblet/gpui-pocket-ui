// Modified by gpui-pocket (c-noblet/gpui-pocket).
//! # Material Design 3 Components
//!
//! A comprehensive library of Material Design 3 components built with raw
//! GPUI primitives. These components follow the MD3 specification for
//! color, typography, shape, and motion tokens.
//!
//! ## Architecture
//!
//! All components use a **builder pattern** and implement `IntoElement`,
//! making them composable with GPUI's standard `.child(...)` API. Click
//! handlers use GPUI's `on_mouse_down` signature, so `cx.listener(...)`
//! works directly.
//!
//! ## Theme System
//!
//! Components consume a [`theme::MaterialTheme`] struct that provides all
//! MD3 color tokens. Use `MaterialTheme::dark()` or `MaterialTheme::light()`
//! for the baseline schemes, or `MaterialTheme::from_appearance(dark)` for
//! dynamic switching.
//!
//! ## Component Catalog
//!
//! ### Theme & Tokens
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`theme`] | MD3 color tokens, type scale, shape scale, elevation, motion |
//!
//! ### Layout & Scaffold
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`scaffold`] | Top-level visual layout: top bar, body, bottom bar, FAB, drawer |
//!
//! ### Navigation
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`app_bar`] | Top app bars: center-aligned, small, medium, large |
//! | [`navigation_bar`] | Bottom navigation bar with icon + label items |
//! | [`navigation_rail`] | Vertical navigation rail for tablet/desktop |
//! | [`navigation_drawer`] | Standard and modal navigation drawers |
//! | [`tab_bar`] | Primary and secondary tab bars |
//!
//! ### Buttons & Actions
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`button`] | ElevatedButton, FilledButton, FilledTonalButton, OutlinedButton, TextButton, IconButton |
//! | [`fab`] | FloatingActionButton (small, regular, large) and ExtendedFab |
//! | [`segmented`] | SegmentedButton |
//! | [`bottom_app_bar`] | BottomAppBar |
//!
//! ### Form Controls
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`checkbox`] | Checkbox |
//! | [`radio`] | Radio, RadioGroup |
//! | [`switch`] | Switch |
//! | [`slider`] | Slider, RangeSlider |
//!
//! ### Containers & Content
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`card`] | Card (filled, elevated, outlined) and CardBuilder |
//! | [`list_tile`] | ListTile |
//! | [`expansion_tile`] | ExpansionTile |
//! | [`chip`] | Chip variants |
//! | [`divider`], [`badge`], [`tooltip`] | Divider, Badge, Tooltip |
//!
//! ### Feedback & Overlays
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`snackbar`] | Single-line and multi-line snackbar banners |
//! | [`bottom_sheet`] | Modal bottom sheet with drag handle |
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use gpui_pocket_ui::material::theme::MaterialTheme;
//! use gpui_pocket_ui::material::button::FilledButton;
//! use gpui_pocket_ui::material::card::CardBuilder;
//! use gpui_pocket_ui::material::scaffold::Scaffold;
//!
//! let theme = MaterialTheme::dark();
//!
//! let my_button = FilledButton::new("Accept", theme)
//!     .on_click(cx.listener(|this, _, _, cx| { /* ... */ }));
//!
//! let my_card = CardBuilder::new(theme)
//!     .title("Hello")
//!     .body("World")
//!     .build();
//! ```

// ═══════════════════════════════════════════════════════════════════════════════
//  Module declarations
// ═══════════════════════════════════════════════════════════════════════════════

// ── Theme & tokens ───────────────────────────────────────────────────────────
pub mod theme;

// ── Layout & scaffold ────────────────────────────────────────────────────────
pub mod scaffold;

// ── Navigation ───────────────────────────────────────────────────────────────
pub mod app_bar;
pub mod navigation_bar;
pub mod navigation_drawer;
pub mod navigation_rail;
pub mod tab_bar;

// ── Buttons & actions ────────────────────────────────────────────────────────
pub mod button;
pub mod fab;

// ── Form controls ────────────────────────────────────────────────────────────
pub mod checkbox;
pub mod controls;
pub mod radio;
pub mod slider;
pub mod switch;
pub mod text_field;
pub mod text_input;

// ── Feedback & overlays ──────────────────────────────────────────────────────
pub mod dialog;
pub mod full_screen_dialog;
pub mod menu;
pub mod progress_indicator;
pub mod search_bar;
pub mod simple_dialog;

// ── Containers & content ─────────────────────────────────────────────────────
pub mod badge;
pub mod bottom_app_bar;
pub mod card;
pub mod chip;
pub mod divider;
pub mod expansion_tile;
pub mod list_tile;
pub mod segmented;
pub mod tooltip;

pub mod bottom_sheet;
pub mod snackbar;

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Theme
// ═══════════════════════════════════════════════════════════════════════════════

pub use theme::{ElevationLevel, MaterialTheme, MotionDuration, ShapeScale, StateLayer, TypeScale};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Layout
// ═══════════════════════════════════════════════════════════════════════════════

pub use scaffold::Scaffold;

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Navigation
// ═══════════════════════════════════════════════════════════════════════════════

pub use app_bar::TopAppBar;
pub use navigation_bar::{NavigationBarBuilder, NavigationItem};
pub use navigation_drawer::{ModalNavigationDrawer, NavigationDrawer};
pub use navigation_rail::NavigationRail;
pub use tab_bar::TabBar;

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Buttons & Actions
// ═══════════════════════════════════════════════════════════════════════════════

pub use button::{
    ElevatedButton, FilledButton, FilledTonalButton, IconButton, IconButtonStyle, OutlinedButton,
    TextButton,
};
pub use fab::{ExtendedFab, FabColor, FabSize, FloatingActionButton};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Form Controls
// ═══════════════════════════════════════════════════════════════════════════════

pub use checkbox::{Checkbox, CheckboxState};
pub use radio::{Radio, RadioGroup};
pub use slider::{RangeSlider, Slider};
pub use switch::Switch;

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Containers & Content
// ═══════════════════════════════════════════════════════════════════════════════

pub use badge::{Badge, BadgeType};
pub use bottom_app_bar::BottomAppBar;
pub use card::{Card, CardBuilder, CardVariant};
pub use chip::{Chip, ChipType};
pub use divider::Divider;
pub use expansion_tile::ExpansionTile;
pub use list_tile::{ListTile, ListTileDensity};
pub use segmented::{SegmentedButton, SegmentedButtonMode};
pub use tooltip::{Tooltip, TooltipVariant};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Feedback & Overlays
// ═══════════════════════════════════════════════════════════════════════════════

pub use bottom_sheet::{bottom_sheet, sheet_item};
pub use dialog::BasicDialog;
pub use full_screen_dialog::FullScreenDialog;
pub use menu::{Menu, MenuAnchor};
pub use progress_indicator::{CircularProgressIndicator, LinearProgressIndicator};
pub use search_bar::{SearchBar, SearchView};
pub use simple_dialog::SimpleDialog;
pub use snackbar::snackbar;
pub use text_field::TextField;
pub use text_input::TextInput;
