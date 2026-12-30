// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).
//! Components for GPUI apps on a phone, built on `gpui-pocket`.
//!
//! - [`material`]: Material Design 3.
//! - [`glass`]: frosted, translucent panels and iOS-style controls.
//!
//! Call [`init`] once, give the app's assets through [`icon::Assets`], and build
//! Components as `docs/component-model.md` says.
//!
//! Every Component is a Draft (see the README).

mod a11y;
pub mod focus;
mod font_scale;
pub mod glass;
pub mod icon;
mod long_press;
pub mod material;
pub mod overlay;
pub mod pressable;
mod sideways;
#[cfg(test)]
mod test_support;
pub mod theme;

/// Set the app's theme and bind tab, shift-tab, and Back and escape in overlays.
pub fn init(theme: theme::Theme, cx: &mut gpui::App) {
    cx.set_global(theme);
    focus::bind(cx);
    material::text_field::bind_keys(cx);
    material::markdown::bind_keys(cx);
}
