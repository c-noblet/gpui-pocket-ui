// Modified by the shared fork (c-noblet/gpui-mobile).

//! Form example screen — demonstrates Material Design 3 input components
//! composed into a realistic form layout with interactive state.

use gpui::{Context, div, prelude::*, px, rgb};
use gpui_pocket_ui::material::{
    Button, Card, CardVariant, Checkbox, CircularProgressIndicator, MaterialTheme, Radio,
    RadioGroup, Slider, Switch, Variant,
};
use std::cell::RefCell;

use super::Router;

/// Mutable state backing the Material Form demo screen.
#[derive(Debug, Clone)]
#[expect(missing_docs, reason = "baseline")]
pub struct FormState {
    pub notifications: bool,
    pub auto_update: bool,
    pub account_type: u8,     // 0=personal, 1=business, 2=education
    pub interests: [bool; 4], // tech, design, science, music
    pub skill_level: f32,
    pub experience: f32,
    pub terms_accepted: bool,
    pub newsletter: bool,
}

impl Default for FormState {
    fn default() -> Self {
        Self {
            notifications: true,
            auto_update: true,
            account_type: 0,
            interests: [true, false, true, false],
            skill_level: 0.6,
            experience: 0.3,
            terms_accepted: false,
            newsletter: false,
        }
    }
}

/// All mutable state for the form screen, stored in a thread-local.
#[expect(missing_docs, reason = "baseline")]
pub struct FormScreenState {
    pub form: FormState,
    /// Y coordinate where the pull gesture started (None if not pulling).
    pub pull_start_y: Option<f32>,
    /// Current pull distance in pixels.
    pub pull_distance: f32,
    /// Whether the refresh is currently active (showing spinner).
    pub refreshing: bool,
}

impl Default for FormScreenState {
    fn default() -> Self {
        Self {
            form: FormState::default(),
            pull_start_y: None,
            pull_distance: 0.0,
            refreshing: false,
        }
    }
}

thread_local! {
    pub(crate) static FORM_STATE: RefCell<FormScreenState> = RefCell::new(FormScreenState::default());
}

/// Render the Material Form example screen with interactive controls.
#[expect(clippy::shadow_unrelated, clippy::too_many_lines, reason = "baseline")]
pub fn render(router: &Router, cx: &mut Context<Router>) -> impl IntoElement {
    let dark = router.dark_mode;
    let theme = MaterialTheme::from_appearance(dark);
    let sub_text: u32 = if dark {
        super::SUBTEXT
    } else {
        super::LIGHT_SUBTEXT
    };

    let (
        notifications,
        auto_update,
        account_type,
        interests,
        skill_level,
        experience,
        terms_accepted,
        newsletter,
        pull_distance,
        refreshing,
    ) = FORM_STATE.with(|s| {
        let state = s.borrow();
        let f = &state.form;
        (
            f.notifications,
            f.auto_update,
            f.account_type,
            f.interests,
            f.skill_level,
            f.experience,
            f.terms_accepted,
            f.newsletter,
            state.pull_distance,
            state.refreshing,
        )
    });

    div()
        .id("form-pull-container")
        .flex()
        .flex_col()
        .flex_1()
        .gap_4()
        .px_4()
        .py_6()
        // ── Pull-to-refresh indicator ──────────────────────────────────
        .when(pull_distance > 10.0 || refreshing, |d| {
            let indicator_opacity = if refreshing {
                1.0
            } else {
                (pull_distance / 80.0).min(1.0)
            };
            let indicator_scale = if refreshing {
                1.0
            } else {
                (pull_distance / 80.0).min(1.0)
            };
            d.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .h(px(pull_distance.max(if refreshing { 60.0 } else { 0.0 })))
                    .opacity(indicator_opacity)
                    .child(
                        CircularProgressIndicator::new(theme)
                            .progress(indicator_scale)
                            .diameter(28.0)
                            .stroke_width(3.0),
                    )
                    .when(pull_distance > 80.0, |d| {
                        d.child(
                            div()
                                .text_xs()
                                .text_color(rgb(sub_text))
                                .mt_1()
                                .child("Release to refresh"),
                        )
                    }),
            )
        })
        // ── Section: Preferences ─────────────────────────────────────────
        .child(section_header("Preferences", sub_text))
        .child(
            Card::new("prefs", "Preferences")
                .variant(CardVariant::Outlined)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child(
                            Switch::new("notif-switch", "Enable notifications")
                                .on(notifications)
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.notifications = !state.form.notifications;
                                    });
                                    cx.notify();
                                })),
                        )
                        .child(div().h(px(1.0)).mx_4().bg(rgb(theme.outline_variant)))
                        .child(
                            Switch::new("dark-switch", "Dark mode")
                                .on(router.dark_mode)
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_dark(cx))),
                        )
                        .child(div().h(px(1.0)).mx_4().bg(rgb(theme.outline_variant)))
                        .child(
                            Switch::new("update-switch", "Auto-update")
                                .on(auto_update)
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.auto_update = !state.form.auto_update;
                                    });
                                    cx.notify();
                                })),
                        ),
                ),
        )
        // ── Section: Account Type ────────────────────────────────────────
        .child(section_header("Account Type", sub_text))
        .child(
            Card::new("account-card", "Account type")
                .variant(CardVariant::Outlined)
                .child(
                    div().flex().flex_col().gap_3().p_4().child(
                        RadioGroup::new("account", "Account type")
                            .option("Personal")
                            .option("Business")
                            .option("Education")
                            .selected(Some(usize::from(account_type)))
                            .on_select(cx.listener(|_this, index, _, cx| {
                                FORM_STATE.with(|s| {
                                    s.borrow_mut().form.account_type =
                                        u8::try_from(*index).unwrap_or_default();
                                });
                                cx.notify();
                            })),
                    ),
                ),
        )
        // ── Section: Interests ───────────────────────────────────────────
        .child(section_header("Interests", sub_text))
        .child(
            Card::new("interests", "Interests")
                .variant(CardVariant::Outlined)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child(
                            Checkbox::new("cb-tech", "Technology")
                                .checked(interests[0])
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.interests[0] = !state.form.interests[0];
                                    });
                                    cx.notify();
                                })),
                        )
                        .child(
                            Checkbox::new("cb-design", "Design")
                                .checked(interests[1])
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.interests[1] = !state.form.interests[1];
                                    });
                                    cx.notify();
                                })),
                        )
                        .child(
                            Checkbox::new("cb-science", "Science")
                                .checked(interests[2])
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.interests[2] = !state.form.interests[2];
                                    });
                                    cx.notify();
                                })),
                        )
                        .child(
                            Checkbox::new("cb-music", "Music")
                                .checked(interests[3])
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.interests[3] = !state.form.interests[3];
                                    });
                                    cx.notify();
                                })),
                        ),
                ),
        )
        // ── Section: Experience Level ────────────────────────────────────
        .child(section_header("Experience Level", sub_text))
        .child(
            Card::new("experience", "Experience level")
                .variant(CardVariant::Outlined)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child("Skill level, beginner to expert")
                        .child(
                            Slider::new("skill-slider", "Skill level")
                                .value(skill_level)
                                .on_change(cx.listener(|_this, value, _, cx| {
                                    FORM_STATE.with(|s| s.borrow_mut().form.skill_level = *value);
                                    cx.notify();
                                })),
                        )
                        .child("Years of experience, 0 to 10")
                        .child(
                            Slider::new("exp-slider", "Years of experience")
                                .step(0.1)
                                .value(experience)
                                .on_change(cx.listener(|_this, value, _, cx| {
                                    FORM_STATE.with(|s| s.borrow_mut().form.experience = *value);
                                    cx.notify();
                                })),
                        ),
                ),
        )
        // ── Section: Terms ───────────────────────────────────────────────
        .child(
            Card::new("terms", "Terms")
                .variant(CardVariant::Outlined)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child(
                            Checkbox::new("cb-terms", "I agree to the Terms of Service")
                                .checked(terms_accepted)
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.terms_accepted = !state.form.terms_accepted;
                                    });
                                    cx.notify();
                                })),
                        )
                        .child(
                            Checkbox::new("cb-newsletter", "Subscribe to newsletter")
                                .checked(newsletter)
                                .on_click(cx.listener(|_this, _, _, cx| {
                                    FORM_STATE.with(|s| {
                                        let mut state = s.borrow_mut();
                                        state.form.newsletter = !state.form.newsletter;
                                    });
                                    cx.notify();
                                })),
                        ),
                ),
        )
        // ── Action buttons ───────────────────────────────────────────────
        .child(
            div()
                .flex()
                .flex_row()
                .gap_3()
                .justify_end()
                .child(Button::new("btn-cancel", "Cancel").variant(Variant::Text))
                .child(Button::new("btn-draft", "Save Draft").variant(Variant::Outlined))
                .child(Button::new("btn-submit", "Submit")),
        )
        // ── Disabled state examples ──────────────────────────────────────
        .child(section_header("Disabled States", sub_text))
        .child(
            Card::new("disabled-states", "Disabled states")
                .variant(CardVariant::Outlined)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child(
                            Checkbox::new("cb-disabled", "Disabled checked")
                                .checked(true)
                                .disabled(true),
                        )
                        .child(
                            Switch::new("sw-disabled", "Disabled switch")
                                .on(true)
                                .disabled(true),
                        )
                        .child(
                            Radio::new("radio-disabled", "Disabled radio")
                                .selected(true)
                                .disabled(true),
                        )
                        .child(
                            Slider::new("slider-disabled", "Disabled slider")
                                .value(0.5)
                                .disabled(true),
                        ),
                ),
        )
        // ── Footer ───────────────────────────────────────────────────────
        .child(
            div().flex().flex_col().items_center().py_6().child(
                div()
                    .text_xs()
                    .text_color(rgb(sub_text))
                    .child("Form built with Material Design 3 components"),
            ),
        )
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn section_header(label: &str, color: u32) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(color))
        .child(label.to_string())
}
