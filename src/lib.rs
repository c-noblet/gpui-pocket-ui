// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
//! Components for GPUI apps on a phone, built on `gpui-pocket`.
//!
//! - [`material`]: Material Design 3.
//! - [`glass`]: frosted, translucent panels and iOS-style controls.
//! - [`shared`]: progress bars, avatars, badges, stat cards and skeleton loaders.
//!
//! Every Component is a Draft (see the README).

pub mod common;
pub mod glass;
pub mod material;
pub mod shared;

pub use common::{design_language_header, section_label};
