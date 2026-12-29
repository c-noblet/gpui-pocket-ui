// Modified by the shared fork (c-noblet/gpui-mobile).
// Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! What the form controls share.

use gpui::{MouseDownEvent, Window};

// ── Click handler alias ──────────────────────────────────────────────────────

pub(super) type ClickHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static>;

// Label gap
pub(super) const LABEL_GAP: f32 = 12.0;
