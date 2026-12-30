//! The pages of the input Components.

use gpui::{App, ClickEvent, Context, Div, Entity, SharedString, Window, div, prelude::*};
use gpui_pocket_ui::icon::{ADD, Icon};
use gpui_pocket_ui::icon::{CHECK, CLOSE, SEARCH};
use gpui_pocket_ui::material::code_input::{CodeInput, CodeInputEvent};
use gpui_pocket_ui::material::date_picker::{Date, DateNames, Month, Weekday};
use gpui_pocket_ui::material::fab::Fab;
use gpui_pocket_ui::material::fab_menu::{FabMenu, FabMenuItem};
use gpui_pocket_ui::material::flow_stepper::{FlowStepper, Step};
use gpui_pocket_ui::material::menu::{Menu, MenuAnchor, MenuItem};
use gpui_pocket_ui::material::text_field::{TextField, TextFieldEvent};
use gpui_pocket_ui::material::time_input::{Time, TimeInput, TimeInputEvent, TimeLabels};
use gpui_pocket_ui::material::toolbar::{Toolbar, ToolbarVariant};
use gpui_pocket_ui::material::{
    Autocomplete, Button, ButtonGroup, DatePicker, NumberStepper, Rating, Select, SplitButton,
    Variant,
};
use gpui_pocket_ui::overlay::{OverlayHost, OverlayState};

use super::Router;
use crate::common::{column, section_label};

/// What the input pages hold.
pub(crate) struct State {
    size: Option<usize>,
    size_menu: OverlayState,
    size_anchor: MenuAnchor,
    city: Entity<TextField>,
    city_typed: bool,
    guests: i64,
    month: Option<Month>,
    date: Option<Date>,
    alarm: Entity<TimeInput>,
    alarm_set: Option<Time>,
    meeting: Entity<TimeInput>,
    code: Entity<CodeInput>,
    code_done: Option<SharedString>,
    wrong_code: Entity<CodeInput>,
    filled_code: Entity<CodeInput>,
    stars: u8,
    step: usize,
    sent: SharedString,
    send_menu: OverlayState,
    send_anchor: MenuAnchor,
    add_menu: OverlayState,
    add_anchor: MenuAnchor,
    added: SharedString,
}

impl State {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Router>) -> Self {
        let city = cx.new(|cx| TextField::new("city", "City", cx));
        cx.subscribe(&city, |this: &mut Router, _, event, cx| {
            if *event == TextFieldEvent::Changed {
                this.inputs.city_typed = true;
                cx.notify();
            }
        })
        .detach();
        let wrong_code = cx.new(|cx| CodeInput::new("code-wrong", "Code", 4, window, cx));
        wrong_code.update(cx, |input, cx| {
            input.set_error(Some("This code has expired".into()), cx);
        });
        Self {
            size: None,
            size_menu: OverlayState::new(cx),
            size_anchor: MenuAnchor::new(),
            city,
            city_typed: false,
            guests: 2,
            month: Month::new(2026, 3),
            date: None,
            alarm: alarm(window, cx),
            alarm_set: None,
            meeting: cx.new(|cx| {
                let period = Some(["AM".into(), "PM".into()]);
                TimeInput::new(
                    "meeting",
                    "Meeting",
                    words(),
                    period,
                    Time::new(14, 30),
                    window,
                    cx,
                )
            }),
            code: code_input(window, cx),
            code_done: None,
            wrong_code,
            filled_code: cx.new(|cx| {
                CodeInput::new("code-filled", "Filled code", 4, window, cx)
                    .fill(|colors| colors.surface_container_high)
            }),
            stars: 0,
            step: 1,
            sent: "Nothing sent".into(),
            send_menu: OverlayState::new(cx),
            send_anchor: MenuAnchor::new(),
            add_menu: OverlayState::new(cx),
            add_anchor: MenuAnchor::new(),
            added: "Nothing added".into(),
        }
    }
}

fn size(state: &State) -> Select {
    Select::new("size", "Size")
        .option("Small")
        .option("Medium")
        .option("Large")
        .selected(state.size)
}

/// The select page.
pub(crate) fn select(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let field = size(state)
        .supporting("Used for new orders")
        .on_open(cx.listener(|this, _, window, cx| {
            this.inputs.size_menu.open(window, cx);
            cx.notify();
        }));
    let compact = size(state)
        .fill(|colors| colors.surface_container_high)
        .hide_label()
        .height(40.0)
        .on_open(cx.listener(|this, _, window, cx| {
            this.inputs.size_menu.open(window, cx);
            cx.notify();
        }));
    column()
        .child(section_label("Select"))
        .child(state.size_anchor.wrap(field))
        .child(section_label("Filled, label hidden, 40 high"))
        .child(compact)
        .child(section_label("Error"))
        .child(
            Select::new("size-error", "Colour")
                .option("Red")
                .error(Some("Pick a colour".into())),
        )
        .child(section_label("Disabled"))
        .child(
            Select::new("size-off", "Country")
                .option("France")
                .selected(Some(0))
                .disabled(true),
        )
}

/// The overlays of the input pages.
pub(crate) fn host(host: OverlayHost, state: &State, cx: &mut Context<Router>) -> OverlayHost {
    host.overlay(add_menu(state, cx))
        .overlay(send_menu(state, cx))
        .overlay(size(state).menu(
            &state.size_menu,
            &state.size_anchor,
            cx.listener(|this: &mut Router, index: &usize, window, cx| {
                this.inputs.size = Some(*index);
                this.inputs.size_menu.close(window, cx);
                cx.notify();
            }),
            cx.listener(|this: &mut Router, _, window, cx| {
                this.inputs.size_menu.close(window, cx);
                cx.notify();
            }),
        ))
}

const CITIES: [&str; 6] = ["Lille", "Lyon", "Marseille", "Nantes", "Paris", "Pau"];

fn matching(state: &State, cx: &App) -> Vec<&'static str> {
    let typed = state.city.read(cx).text().to_lowercase();
    let open = state.city_typed && !typed.is_empty();
    CITIES
        .into_iter()
        .filter(|city| open && city.to_lowercase().starts_with(&typed))
        .collect()
}

/// The autocomplete page.
pub(crate) fn autocomplete(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let found = matching(state, cx);
    let count = format!("{} cities", found.len());
    let mut list = Autocomplete::new("cities", count, &state.city).on_select(cx.listener(
        |this: &mut Router, index: &usize, window, cx| {
            let Some(city) = matching(&this.inputs, cx).get(*index).copied() else {
                return;
            };
            this.inputs.city_typed = false;
            this.inputs
                .city
                .update(cx, |field, cx| field.set_text(city, window, cx));
            cx.notify();
        },
    ));
    for city in found {
        list = list.suggestion(city);
    }
    column()
        .child(section_label("Type a French city, such as \"pa\""))
        .child(list)
}

/// The number stepper page.
pub(crate) fn numbers(router: &Router, cx: &mut Context<Router>) -> Div {
    column()
        .child(section_label("Guests, 1 to 12"))
        .child(
            NumberStepper::new("guests", "Guests", ["One guest less", "One guest more"])
                .bounds(1, 12)
                .value(router.inputs.guests)
                .on_change(cx.listener(|this, to, _, cx| {
                    this.inputs.guests = *to;
                    cx.notify();
                })),
        )
        .child(section_label("Steps of 50, at the upper bound"))
        .child(
            NumberStepper::new("amount", "Amount", ["50 less", "50 more"])
                .bounds(0, 500)
                .step(50)
                .value(500),
        )
        .child(section_label("Disabled"))
        .child(NumberStepper::new("number-off", "Rooms", ["One less", "One more"]).disabled(true))
}

fn names() -> DateNames {
    let words = |text: &str| SharedString::from(text.to_owned());
    DateNames {
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ]
        .map(words),
        weekdays: [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ]
        .map(words),
        short_weekdays: ["M", "T", "W", "T", "F", "S", "S"].map(words),
        previous_month: "Previous month".into(),
        next_month: "Next month".into(),
        today: "today".into(),
    }
}

/// The date picker page. The gallery reads no clock: today is 4 March 2026.
pub(crate) fn date(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let label = |text| gpui::div().px_4().child(section_label(text));
    let page = column().p_0().child(label("Month grid, 2 March to 20 May"));
    let Some(month) = state.month else {
        return page;
    };
    let mut picker = DatePicker::new("date", "Departure", month, names())
        .selected(state.date)
        .bounds(Date::new(2026, 3, 2), Date::new(2026, 5, 20))
        .on_select(cx.listener(|this, date, _, cx| {
            this.inputs.date = Some(*date);
            cx.notify();
        }))
        .on_month(cx.listener(|this, turned, _, cx| {
            this.inputs.month = Some(*turned);
            cx.notify();
        }));
    if let Some(today) = Date::new(2026, 3, 4) {
        picker = picker.today(today);
    }
    let sunday = DatePicker::new("date-sunday", "Week from Sunday", month, names())
        .first_day(Weekday::Sunday);
    page.child(picker)
        .child(label("Week from Sunday, nothing to press"))
        .child(sunday)
}

fn words() -> TimeLabels {
    TimeLabels {
        hour: "Hour".into(),
        minute: "Minute".into(),
        invalid: "Not a time".into(),
    }
}

fn alarm(window: &mut Window, cx: &mut Context<Router>) -> Entity<TimeInput> {
    let alarm =
        cx.new(|cx| TimeInput::new("alarm", "Alarm, 24 hours", words(), None, None, window, cx));
    cx.subscribe(&alarm, |this: &mut Router, _, event, cx| {
        let TimeInputEvent::Changed(time) = event;
        this.inputs.alarm_set = *time;
        cx.notify();
    })
    .detach();
    alarm
}

/// The time input page.
pub(crate) fn time(router: &Router, _: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let set = match state.alarm_set {
        Some(time) => format!("Set: {:02}:{:02}", time.hour(), time.minute()),
        None => "Not set".to_owned(),
    };
    column()
        .child(state.alarm.clone())
        .child(set)
        .child(section_label("12 hours, filled in"))
        .child(state.meeting.clone())
}

fn code_input(window: &mut Window, cx: &mut Context<Router>) -> Entity<CodeInput> {
    let code = cx.new(|cx| CodeInput::new("code", "Code sent to you", 6, window, cx));
    cx.subscribe(&code, |this: &mut Router, _, event: &CodeInputEvent, cx| {
        this.inputs.code_done = match event {
            CodeInputEvent::Completed(typed) => Some(typed.clone()),
            CodeInputEvent::Changed(_) => None,
        };
        cx.notify();
    })
    .detach();
    code
}

/// The code entry page.
pub(crate) fn code(router: &Router, _: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let done = match &state.code_done {
        Some(code) => format!("Complete: {code}"),
        None => "Six digits".to_owned(),
    };
    column()
        .child(state.code.clone())
        .child(done)
        .child(section_label("Error"))
        .child(state.wrong_code.clone())
        .child(section_label("Filled"))
        .child(state.filled_code.clone())
}

fn stars(n: u8) -> String {
    format!("{n} of 5 stars")
}

/// The rating page.
pub(crate) fn rating(router: &Router, cx: &mut Context<Router>) -> Div {
    column()
        .child(
            Rating::new("rating", "Your rating", stars)
                .value(router.inputs.stars)
                .on_change(cx.listener(|this, to, _, cx| {
                    this.inputs.stars = *to;
                    cx.notify();
                })),
        )
        .child(section_label("Read only"))
        .child(Rating::new("rating-none", "Not rated", stars).read_only(true))
        .child(
            Rating::new("rating-average", "Average", stars)
                .value(4)
                .read_only(true),
        )
}

/// The flow stepper page.
pub(crate) fn steps(router: &Router, cx: &mut Context<Router>) -> Div {
    let current = router.inputs.step;
    let step = |title, index: usize, content| {
        let step = Step::new(title).content(content);
        if index < current {
            step.done("Completed")
        } else {
            step
        }
    };
    column()
        .child(section_label("Press a step"))
        .child(
            FlowStepper::new("order", "Order")
                .step(step("Delivery address", 0, "Where it goes."))
                .step(step("Payment", 1, "How you pay."))
                .step(step("Summary", 2, "What you ordered."))
                .current(current)
                .on_select(cx.listener(|this, index, _, cx| {
                    this.inputs.step = *index;
                    cx.notify();
                })),
        )
        .child(section_label("Error, nothing to press"))
        .child(
            FlowStepper::new("upload", "Upload")
                .step(Step::new("Choose the file").done("Completed"))
                .step(Step::new("Send it").error("The server refused it"))
                .step(Step::new("Publish").supporting("Once it is sent"))
                .current(1),
        )
}

fn sent(
    cx: &mut Context<Router>,
    what: &'static str,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
    let router = cx.entity();
    move |_, window, app| {
        router.update(app, |this, inner| {
            this.inputs.sent = what.into();
            this.inputs.send_menu.close(window, inner);
            inner.notify();
        });
    }
}

fn send_menu<'a>(state: &'a State, cx: &mut Context<Router>) -> Menu<'a> {
    let close = cx.listener(|this: &mut Router, _, window, cx| {
        this.inputs.send_menu.close(window, cx);
        cx.notify();
    });
    Menu::new(&state.send_menu, &state.send_anchor, "Ways to send", close)
        .item(MenuItem::new("send-later", "Send later").on_click(sent(cx, "Sent later")))
        .item(MenuItem::new("send-silent", "Send silently").on_click(sent(cx, "Sent silently")))
}

/// The button group page.
pub(crate) fn groups(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let more = cx.listener(|this: &mut Router, _, window, cx| {
        this.inputs.send_menu.open(window, cx);
        cx.notify();
    });
    let split = SplitButton::new("send", "Send", "More ways to send")
        .on_click(sent(cx, "Sent"))
        .on_more(more);
    let other = |id: &'static str, variant| {
        SplitButton::new(id, "Save", "More ways to save").variant(variant)
    };
    column()
        .child(section_label("Split button"))
        .child(div().flex().child(state.send_anchor.wrap(split)))
        .child(state.sent.clone())
        .child(other("save-tonal", Variant::Tonal))
        .child(other("save-elevated", Variant::Elevated))
        .child(other("save-outlined", Variant::Outlined))
        .child(other("save-off", Variant::Filled).disabled(true))
        .child(section_label("Button group"))
        .child(
            ButtonGroup::new("actions", "Actions")
                .button(Button::new("reply", "Reply"))
                .button(Button::new("forward", "Forward").variant(Variant::Tonal))
                .button(Button::new("archive", "Archive").variant(Variant::Outlined)),
        )
}

fn added(
    cx: &mut Context<Router>,
    what: &'static str,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
    let router = cx.entity();
    move |_, window, app| {
        router.update(app, |this, inner| {
            this.inputs.added = what.into();
            this.inputs.add_menu.close(window, inner);
            inner.notify();
        });
    }
}

fn add_menu<'a>(state: &'a State, cx: &mut Context<Router>) -> FabMenu<'a> {
    let close = cx.listener(|this: &mut Router, _, window, cx| {
        this.inputs.add_menu.close(window, cx);
        cx.notify();
    });
    FabMenu::new(&state.add_menu, &state.add_anchor, "Add", "Close", close)
        .item(FabMenuItem::new("add-note", ADD, "Note").on_click(added(cx, "A note")))
        .item(FabMenuItem::new("add-list", ADD, "List").on_click(added(cx, "A list")))
        .item(FabMenuItem::new("add-photo", ADD, "Photo").on_click(added(cx, "A photo")))
}

/// The FAB menu page.
pub(crate) fn fab_menu(router: &Router, cx: &mut Context<Router>) -> Div {
    let state = &router.inputs;
    let open = cx.listener(|this: &mut Router, _, window, cx| {
        this.inputs.add_menu.open(window, cx);
        cx.notify();
    });
    column()
        .child(state.added.clone())
        .child(div().h_48())
        .child(
            div()
                .flex()
                .justify_end()
                .when(state.add_menu.is_open(), |row| row.invisible())
                .child(
                    state
                        .add_anchor
                        .wrap(Fab::new("add", Icon::new(ADD, "Add")).on_click(open)),
                ),
        )
}

/// The toolbar page.
pub(crate) fn toolbar(_: &Router, _: &mut Context<Router>) -> Div {
    let bar = |id: &'static str, label: &'static str, variant| {
        let button =
            |name: &str, icon: Icon| Button::icon(SharedString::from(format!("{id}-{name}")), icon);
        Toolbar::new(id, label)
            .variant(variant)
            .child(button("add", Icon::new(ADD, "Add")))
            .child(button("check", Icon::new(CHECK, "Done")))
            .child(button("search", Icon::new(SEARCH, "Search")))
            .child(button("close", Icon::new(CLOSE, "Close")))
    };
    column()
        .child(section_label("Floating"))
        .child(
            div()
                .flex()
                .justify_center()
                .child(bar("tools", "Tools", ToolbarVariant::Floating)),
        )
        .child(section_label("Vertical"))
        .child(
            div()
                .flex()
                .child(bar("side", "Side tools", ToolbarVariant::Vertical)),
        )
        .child(section_label("Docked"))
        .child(bar("docked", "Docked tools", ToolbarVariant::Docked))
}
