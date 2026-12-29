// Modified by gpui-pocket (c-noblet/gpui-pocket).
//! # Material Design 3 Components
//!
//! A comprehensive library of Material Design 3 components built with raw
//! GPUI primitives. These components follow the MD3 specification for
//! color, typography, shape, and motion tokens.
//!
//! ## Architecture
//!
//! All components use a **builder pattern** and compose with GPUI's
//! `.child(...)`. `button` and `dialog` follow `docs/component-model.md`: they
//! read [`crate::theme::Theme`] and act on release. The others are Drafts that
//! take a [`theme::MaterialTheme`] and act on `on_mouse_down`.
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
//! | [`navigation_drawer`] | NavigationDrawer, standing and modal |
//! | [`tab_bar`] | Primary and secondary tab bars |
//!
//! ### Buttons & Actions
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`button`] | Button: filled, tonal, elevated, outlined, text, icon |
//! | [`fab`] | Fab: small, regular, large and extended |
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
//! | [`text_field`] | TextField, search bar |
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
//! | [`bottom_sheet`] | BottomSheet, modal, with a drag handle |
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use gpui_pocket_ui::material::theme::MaterialTheme;
//! use gpui_pocket_ui::material::button::Button;
//! use gpui_pocket_ui::material::card::CardBuilder;
//! use gpui_pocket_ui::material::scaffold::Scaffold;
//!
//! let theme = MaterialTheme::dark();
//!
//! let my_button = Button::new("accept", "Accept")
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
mod destination;
pub mod navigation_bar;
pub mod navigation_drawer;
pub mod navigation_rail;
pub mod tab_bar;

// ── Buttons & actions ────────────────────────────────────────────────────────
pub mod button;
#[cfg(test)]
mod conformance;
pub mod fab;

// ── Form controls ────────────────────────────────────────────────────────────
pub mod checkbox;
pub mod radio;
pub mod slider;
pub mod switch;
pub mod text_field;
mod toggle;

// ── Feedback & overlays ──────────────────────────────────────────────────────
pub mod dialog;
pub mod full_screen_dialog;
pub mod menu;
#[cfg(test)]
mod overlay_conformance;
pub mod progress_indicator;
mod row;
pub mod search_view;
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

pub use app_bar::{TopAppBar, TopAppBarVariant};
pub use destination::Destination;
pub use navigation_bar::NavigationBar;
pub use navigation_drawer::{DrawerItem, NavigationDrawer};
pub use navigation_rail::NavigationRail;
pub use tab_bar::{Tab, TabBar, TabBarVariant};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Buttons & Actions
// ═══════════════════════════════════════════════════════════════════════════════

pub use button::{Button, Variant};
pub use fab::{Fab, FabColor, FabSize};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Form Controls
// ═══════════════════════════════════════════════════════════════════════════════

pub use checkbox::{CheckState, Checkbox};
pub use radio::{Radio, RadioGroup};
pub use slider::{RangeSlider, Slider};
pub use switch::Switch;

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Containers & Content
// ═══════════════════════════════════════════════════════════════════════════════

pub use badge::{Badge, BadgeType};
pub use bottom_app_bar::BottomAppBar;
pub use card::{Card, CardVariant};
pub use chip::{Chip, ChipKind};
pub use divider::Divider;
pub use expansion_tile::ExpansionTile;
pub use list_tile::ListTile;
pub use segmented::SegmentedButton;
pub use tooltip::{RichTooltip, Tooltip};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Feedback & Overlays
// ═══════════════════════════════════════════════════════════════════════════════

pub use bottom_sheet::BottomSheet;
pub use dialog::Dialog;
pub use full_screen_dialog::FullScreenDialog;
pub use menu::{Menu, MenuAnchor, MenuItem};
pub use progress_indicator::{CircularProgressIndicator, LinearProgressIndicator};
pub use search_view::{SearchSuggestion, SearchView};
pub use simple_dialog::{DialogOption, SimpleDialog};
pub use snackbar::snackbar;
pub use text_field::{TextField, TextFieldEvent};
