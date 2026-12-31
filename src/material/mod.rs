// Modified by gpui-pocket (c-noblet/gpui-pocket).
//! # Material Design 3 Components
//!
//! Built as `docs/component-model.md` says: a Component reads [`crate::theme::Theme`],
//! takes an id and a label, and acts on release.
//!
//! ## Component Catalog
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
//! | [`swipe_row`] | SwipeRow: actions behind a row |
//! | [`reorder_list`] | ReorderList |
//! | [`data_table`] | DataTable |
//! | [`carousel`] | Carousel |
//! | [`pager`] | Pager with dots |
//! | [`empty_state`], [`picture`] | EmptyState; Picture, an image and its states |
//! | [`scroll_page`] | ScrollPage: a page that keeps the focused field above the keyboard |
//! | [`long_list`] | LongList, built on demand, with pull to refresh |
//! | [`expansion_tile`] | ExpansionTile |
//! | [`chip`] | Chip variants |
//! | [`divider`], [`badge`], [`tooltip`] | Divider, Badge, Tooltip |
//! | [`avatar`], [`stat_card`] | Avatar, StatCard |
//! | [`markdown`] | Markdown, read-only and selectable |
//!
//! ### Feedback & Overlays
//!
//! | Module | Description |
//! |--------|-------------|
//! | [`snackbar`] | SnackbarHost: short messages with an action |
//! | [`bottom_sheet`] | BottomSheet, modal, with a drag handle |
//! | [`progress_indicator`], [`skeleton`] | Progress, linear and circular; Skeleton |

// ═══════════════════════════════════════════════════════════════════════════════
//  Module declarations
// ═══════════════════════════════════════════════════════════════════════════════

// ── Layout & scaffold ────────────────────────────────────────────────────────
pub mod scaffold;

// ── Navigation ───────────────────────────────────────────────────────────────
pub mod app_bar;
mod destination;
pub mod navigation_bar;
pub mod navigation_drawer;
pub mod navigation_rail;
pub mod pager;
mod pan;
pub mod tab_bar;

// ── Buttons & actions ────────────────────────────────────────────────────────
pub mod button;
#[cfg(test)]
mod conformance;
pub mod fab;

// ── Form controls ────────────────────────────────────────────────────────────
pub mod checkbox;
pub mod radio;
pub mod reorder_list;
pub mod slider;
pub mod switch;
pub mod text_field;
mod toggle;
mod words;

// ── Feedback & overlays ──────────────────────────────────────────────────────
#[cfg(test)]
mod border_tests;
pub mod dialog;
pub mod empty_state;
#[cfg(test)]
mod fill_tests;
pub mod full_screen_dialog;
pub mod menu;
#[cfg(test)]
mod overlay_conformance;
pub mod progress_indicator;
#[cfg(test)]
mod readable_tests;
#[cfg(test)]
mod role_tests;
mod row;
pub mod search_view;
#[cfg(test)]
mod shape_tests;
pub mod simple_dialog;
#[cfg(test)]
mod text_option_tests;

// ── Containers & content ─────────────────────────────────────────────────────
pub mod avatar;
pub mod badge;
pub mod bottom_app_bar;
pub mod card;
pub mod carousel;
pub mod chip;
pub mod data_table;
#[cfg(feature = "mermaid")]
mod diagram;
pub mod divider;
#[cfg(any(feature = "math", feature = "mermaid"))]
mod drawing;
pub mod expansion_tile;
mod flow;
#[cfg(feature = "math")]
mod formula;
pub mod list_tile;
pub mod long_list;
pub mod markdown;
pub mod picture;
pub mod ruby;
pub mod scroll_page;
pub mod segmented;
pub mod skeleton;
pub mod swipe_row;
pub mod tooltip;

pub mod bottom_sheet;
pub mod snackbar;
pub mod stat_card;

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
pub use pager::Pager;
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
pub use reorder_list::{ReorderItem, ReorderList};
pub use slider::{RangeSlider, Slider};
pub use switch::Switch;

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Containers & Content
// ═══════════════════════════════════════════════════════════════════════════════

pub use avatar::{Avatar, AvatarStatus};
pub use badge::{Badge, BadgeVariant};
pub use bottom_app_bar::BottomAppBar;
pub use card::{Card, CardVariant};
pub use carousel::{Carousel, CarouselItem};
pub use chip::{Chip, ChipKind};
pub use data_table::{Column, DataTable, SortOrder};
pub use divider::Divider;
pub use empty_state::EmptyState;
pub use expansion_tile::ExpansionTile;
pub use list_tile::ListTile;
pub use long_list::{LongList, LongListState};
pub use markdown::Markdown;
pub use picture::Picture;
pub use ruby::Ruby;
pub use scroll_page::ScrollPage;
pub use segmented::SegmentedButton;
pub use skeleton::{Bone, Skeleton};
pub use swipe_row::{SwipeAction, SwipeRow};
pub use tooltip::{RichTooltip, Tooltip};

// ═══════════════════════════════════════════════════════════════════════════════
//  Convenience re-exports — Feedback & Overlays
// ═══════════════════════════════════════════════════════════════════════════════

pub use bottom_sheet::BottomSheet;
pub use dialog::Dialog;
pub use full_screen_dialog::FullScreenDialog;
pub use menu::{Menu, MenuAnchor, MenuItem, Submenu};
pub use progress_indicator::{CircularProgressIndicator, LinearProgressIndicator};
pub use search_view::{SearchSuggestion, SearchView};
pub use simple_dialog::{DialogOption, SimpleDialog};
pub use snackbar::{Snackbar, SnackbarDuration, SnackbarHost};
pub use stat_card::{StatCard, Trend};
pub use text_field::{TextField, TextFieldEvent};

// ── Inputs ───────────────────────────────────────────────────────────────────
pub mod autocomplete;
pub mod button_group;
mod calendar;
pub mod code_input;
pub mod date_picker;
pub mod fab_menu;
pub mod flow_stepper;
pub mod number_stepper;
pub mod rating;
pub mod select;
pub mod time_input;
pub mod toolbar;

pub use autocomplete::Autocomplete;
pub use button_group::{ButtonGroup, SplitButton};
pub use code_input::{CodeInput, CodeInputEvent};
pub use date_picker::{Date, DateNames, DatePicker, Month, Weekday};
pub use fab_menu::{FabMenu, FabMenuItem};
pub use flow_stepper::{FlowStepper, Step};
pub use number_stepper::NumberStepper;
pub use rating::Rating;
pub use select::Select;
pub use time_input::{Time, TimeInput, TimeInputEvent, TimeLabels};
pub use toolbar::{Toolbar, ToolbarVariant};
