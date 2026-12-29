// Modified by gpui-pocket (c-noblet/gpui-pocket).
//! # Material Design 3 Components
//!
//! Built as `docs/component-model.md` says: a Component reads [`crate::theme::Theme`],
//! takes an id and a label, and acts on release.
//!
//! [`badge`] and [`progress_indicator`] do not yet: they are Drafts that take a
//! [`theme::MaterialTheme`].
//!
//! ## Component Catalog
//!
//! ### Theme & Tokens
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`theme`] | The old tokens, for badge and progress |
//!
//! ### Layout & Scaffold
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`scaffold`] | The frame of a screen: top bar, body, bottom bar, floating |
//!
//! ### Navigation
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`app_bar`] | Top app bars: center-aligned, small, medium, large |
//! | [`navigation_bar`] | Navigation bar |
//! | [`navigation_rail`] | Navigation rail, down the side |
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
//! | [`card`] | Card: filled, elevated, outlined |
//! | [`list_tile`] | ListTile |
//! | [`expansion_tile`] | ExpansionTile |
//! | [`chip`] | Chip variants |
//! | [`divider`], [`badge`], [`tooltip`] | Divider, Badge, Tooltip |
//!
//! ### Feedback & Overlays
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`snackbar`] | SnackbarHost: short messages with an action |
//! | [`bottom_sheet`] | BottomSheet, modal, with a drag handle |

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
pub mod avatar;
pub mod badge;
pub mod bottom_app_bar;
pub mod card;
pub mod chip;
pub mod divider;
pub mod expansion_tile;
pub mod list_tile;
pub mod segmented;
pub mod skeleton;
pub mod tooltip;

pub mod bottom_sheet;
pub mod snackbar;
pub mod stat_card;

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

pub use avatar::{Avatar, AvatarStatus};
pub use badge::{Badge, BadgeVariant};
pub use bottom_app_bar::BottomAppBar;
pub use card::{Card, CardVariant};
pub use chip::{Chip, ChipKind};
pub use divider::Divider;
pub use expansion_tile::ExpansionTile;
pub use list_tile::ListTile;
pub use segmented::SegmentedButton;
pub use skeleton::{Bone, Skeleton};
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
pub use snackbar::{Snackbar, SnackbarDuration, SnackbarHost};
pub use stat_card::{StatCard, Trend};
pub use text_field::{TextField, TextFieldEvent};
