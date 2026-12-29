//! # Shared Components
//!
//! Cross-platform UI patterns that work with any design language — stat cards.
//!
//! These components use a neutral Catppuccin Mocha colour palette by default
//! and adapt to dark / light mode. They can be used alongside both the
//! [`super::glass`] and [`super::material`] design-language modules.
//!
//! ## Components
//!
//! | Component | Description |
//! |-----------|-------------|
//! | [`stat_cards`] / [`stat_card`] | Metric cards with title, value, and trend |

pub mod stat_cards;

// ── Convenience re-exports ───────────────────────────────────────────────────

// Stat cards
pub use stat_cards::{stat_card, stat_cards};
