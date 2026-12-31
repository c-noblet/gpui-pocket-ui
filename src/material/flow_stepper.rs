// New in gpui-pocket-ui (c-noblet/gpui-pocket-ui).

//! The steps of a flow, down the page, with the content of the current one.
//!
//! ```rust,ignore
//! FlowStepper::new("order", "Order")
//!     .step(Step::new("Address").done("Completed"))
//!     .step(Step::new("Payment").content(payment_form))
//!     .step(Step::new("Summary"))
//!     .current(1)
//!     .on_select(cx.listener(|this, step, _, cx| this.go_to(*step, cx)));
//! ```
//!
//! Material 3 has no specification for it: the marks take its colour roles and type scale.

use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::{
    AnyElement, App, Div, ElementId, Hsla, SharedString, Window, div, prelude::*, px, rems,
};

use crate::icon::{CHECK, CLOSE, glyph};
use crate::pressable::{OnClick, TARGET, pressable, state_layer};
use crate::theme::{Colors, Theme};

/// Side of the mark of a step, in rems so that its number fits, and of the icon in it.
const MARK: f32 = 1.5;
const MARK_ICON: f32 = 16.0;
/// Room between the mark and the title.
const GAP: f32 = 12.0;
/// Room above and below a title that wraps.
const PADDING_Y: f32 = 8.0;
/// Corner of the pressed layer.
const RADIUS: f32 = 8.0;
/// Size and line of the title, of the help and the number.
const TITLE: (f32, f32) = (1.0, 1.5);
const SMALL: (f32, f32) = (0.75, 1.0);

type OnSelect = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// How far one step is.
enum State {
    Open,
    Done(SharedString),
    Error(SharedString),
}

/// One step of a [`FlowStepper`].
pub struct Step {
    title: SharedString,
    supporting: Option<SharedString>,
    state: State,
    content: Option<AnyElement>,
}

impl Step {
    /// A step still to do, named `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            supporting: None,
            state: State::Open,
            content: None,
        }
    }

    /// A line under the title.
    pub fn supporting(mut self, text: impl Into<SharedString>) -> Self {
        self.supporting = Some(text.into());
        self
    }

    /// Mark it done; `word` is said after its title, such as "Completed".
    pub fn done(mut self, word: impl Into<SharedString>) -> Self {
        self.state = State::Done(word.into());
        self
    }

    /// Mark it wrong; `what` is shown under the title and said after it.
    pub fn error(mut self, what: impl Into<SharedString>) -> Self {
        self.state = State::Error(what.into());
        self
    }

    /// What is shown under it while it is the current one.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

/// Numbered steps, one of them current.
#[derive(IntoElement)]
pub struct FlowStepper {
    id: SharedString,
    label: SharedString,
    steps: Vec<Step>,
    current: usize,
    on_select: Option<OnSelect>,
}

impl FlowStepper {
    /// `label` names the list. The step at index `i` has the id `{id}-{i}`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            steps: Vec::new(),
            current: 0,
            on_select: None,
        }
    }

    /// Add a step.
    pub fn step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    /// The index of the current step.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    /// Make the steps pressable. The app decides which it goes to.
    pub fn on_select(
        mut self,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }
}

fn mark(index: usize, state: &State, current: bool, colors: &Colors) -> Div {
    let mark = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .min_w(rems(MARK))
        .min_h(rems(MARK))
        .rounded_full()
        .text_size(rems(SMALL.0))
        .line_height(rems(SMALL.1));
    match state {
        State::Error(_) => {
            mark.bg(colors.error)
                .child(glyph(CLOSE.into(), colors.on_error, Some(MARK_ICON)))
        }
        State::Done(_) => {
            mark.bg(colors.primary)
                .child(glyph(CHECK.into(), colors.on_primary, Some(MARK_ICON)))
        }
        State::Open => {
            let (fill, ink) = if current {
                (colors.primary, colors.on_primary)
            } else {
                (colors.surface_container_highest, colors.on_surface_variant)
            };
            mark.bg(fill)
                .text_color(ink)
                .child(index.saturating_add(1).to_string())
        }
    }
}

/// What a step says, and the line under its title with its colour.
fn words(step: &Step, colors: &Colors) -> (SharedString, Option<SharedString>, Hsla) {
    let quiet = colors.on_surface_variant;
    let named = |name: String| -> SharedString {
        match &step.supporting {
            Some(line) => format!("{name}, {line}").into(),
            None => name.into(),
        }
    };
    match &step.state {
        State::Open => (
            named(step.title.to_string()),
            step.supporting.clone(),
            quiet,
        ),
        State::Done(word) => {
            let name = named(format!("{}, {word}", step.title));
            (name, step.supporting.clone(), quiet)
        }
        State::Error(what) => {
            let name = format!("{}, {what}", step.title);
            (name.into(), Some(what.clone()), colors.error)
        }
    }
}

/// The mark, the title and the line under it.
fn drawn(index: usize, step: &Step, current: bool, colors: &Colors) -> Div {
    let (_, help, help_color) = words(step, colors);
    let line = |text: SharedString, (size, height): (f32, f32), color: Hsla| {
        div()
            .text_size(rems(size))
            .line_height(rems(height))
            .text_color(color)
            .child(text)
    };
    div()
        .relative()
        .flex()
        .items_center()
        .gap(px(GAP))
        .w_full()
        .min_h(px(TARGET - PADDING_Y))
        .py(px(PADDING_Y))
        .child(mark(index, &step.state, current, colors))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(line(step.title.clone(), TITLE, colors.on_surface))
                .children(help.map(|help| line(help, SMALL, help_color))),
        )
}

/// The mark and the title of a step, pressable when the app listens.
fn header(
    id: ElementId,
    index: usize,
    step: &Step,
    current: bool,
    on_select: Option<OnSelect>,
    colors: &Colors,
) -> AnyElement {
    let (name, ..) = words(step, colors);
    let drawn = drawn(index, step, current, colors);
    let selector = id.clone();
    let Some(select) = on_select else {
        return div()
            .id(id)
            .debug_selector(move || selector.to_string())
            .role(Role::ListItem)
            .aria_label(name)
            .aria_selected(current)
            .child(drawn)
            .into_any_element();
    };
    let on_click: OnClick =
        Rc::new(move |_: &_, w: &mut Window, cx: &mut App| select(&index, w, cx));
    pressable(
        id,
        Role::Button,
        name,
        false,
        colors.primary,
        Some(on_click),
    )
    .flex_none()
    .w_full()
    .rounded(px(RADIUS))
    .aria_selected(current)
    .child(drawn.child(state_layer(colors.on_surface).rounded(px(RADIUS))))
    .into_any_element()
}

impl RenderOnce for FlowStepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::colors(window, cx);
        let (id, current, on_select) = (self.id.clone(), self.current, self.on_select);
        let steps = self.steps.into_iter().enumerate().map(|(index, mut step)| {
            let is_current = index == current;
            let name = ElementId::Name(format!("{id}-{index}").into());
            let content = step.content.take().filter(|_| is_current);
            let header = header(name, index, &step, is_current, on_select.clone(), &colors);
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(header)
                .children(content.map(|content| {
                    // The line under the mark.
                    div()
                        .ml(rems(MARK / 2.0))
                        .pl(rems(MARK / 2.0))
                        .pr(px(GAP))
                        .pb(px(PADDING_Y))
                        .border_l_1()
                        .border_color(colors.outline_variant)
                        .child(content)
                }))
        });
        let steps: Vec<Div> = steps.collect();
        div()
            .id(ElementId::Name(self.id.clone()))
            .role(Role::List)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .children(steps)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::material::conformance::{check, node};
    use crate::test_support::{open, tap, tree};

    struct Page(usize);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            FlowStepper::new("order", "Order")
                .step(Step::new("Address").done("Completed"))
                .step(Step::new("Payment").error("Refused"))
                .step(
                    Step::new("Summary")
                        .content(div().debug_selector(|| "summary".into()).child("Total")),
                )
                .current(self.0)
                .on_select(cx.listener(|page, index, _, cx| {
                    page.0 = *index;
                    cx.notify();
                }))
        }
    }

    #[gpui::test]
    fn only_the_current_step_shows_its_content(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, |_, _| Page(0));
        assert!(cx.debug_bounds("summary").is_none());

        tap(cx, "order-2");
        cx.run_until_parked();

        assert_eq!(page.read_with(cx, |page, _| page.0), 2);
        assert!(cx.debug_bounds("summary").is_some());
        let nodes = tree(cx);
        assert_eq!(node(&nodes, "Order")["role"], "List");
        node(&nodes, "Address, Completed");
        node(&nodes, "Payment, Refused");
        assert_eq!(node(&nodes, "Summary")["selected"], true);
    }

    #[gpui::test]
    fn a_step_is_a_pressable(cx: &mut TestAppContext) {
        check(
            cx,
            "Button",
            |id| id,
            |id, label, disabled, clicks| {
                let select: OnSelect = Rc::new(move |_, _, _| clicks.add());
                let step = Step::new(label.clone());
                if disabled {
                    // A step is never disabled: the shared rules need one that is.
                    return pressable(id, Role::Button, label, true, gpui::black(), None)
                        .into_any_element();
                }
                header(id.into(), 0, &step, false, Some(select), &Colors::light())
            },
        );
    }
}
