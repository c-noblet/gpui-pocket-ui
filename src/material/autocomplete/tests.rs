use gpui::{Context, Render, TestAppContext};

use super::*;
use crate::material::conformance::{check, node};
use crate::material::text_field::TextFieldEvent;
use crate::test_support::{open, tap, tree};

const CITIES: [&str; 3] = ["Paris", "Pau", "Lyon"];

struct Page {
    field: Entity<TextField>,
    open: bool,
}

impl Page {
    fn new(cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| TextField::new("city", "City", cx));
        cx.subscribe(&field, |page: &mut Page, _, event, cx| {
            if *event == TextFieldEvent::Changed {
                page.open = true;
                cx.notify();
            }
        })
        .detach();
        Self { field, open: false }
    }

    fn matching(&self, cx: &App) -> Vec<&'static str> {
        let typed = self.field.read(cx).text().to_lowercase();
        let open = self.open && !typed.is_empty();
        CITIES
            .into_iter()
            .filter(|city| open && city.to_lowercase().starts_with(&typed))
            .collect()
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let matching = self.matching(cx);
        let count = format!("{} cities", matching.len());
        let mut list = Autocomplete::new("cities", count, &self.field).on_select(cx.listener(
            move |page, index: &usize, window, cx| {
                let city = page.matching(cx)[*index];
                page.open = false;
                page.field
                    .update(cx, |field, cx| field.set_text(city, window, cx));
                cx.notify();
            },
        ));
        for city in matching {
            list = list.suggestion(city);
        }
        list
    }
}

#[gpui::test]
fn typing_suggests_and_a_row_fills_the_field(cx: &mut TestAppContext) {
    let (page, cx) = open(cx, |_, cx| Page::new(cx));

    tap(cx, "city");
    cx.simulate_input("pa");
    cx.run_until_parked();
    let nodes = tree(cx);
    assert_eq!(node(&nodes, "2 cities")["role"], "ListBox");
    assert_eq!(node(&nodes, "Pau")["role"], "ListBoxOption");
    let field = cx.debug_bounds("city").unwrap();
    assert!(cx.debug_bounds("cities-0").unwrap().top() >= field.bottom());

    tap(cx, "cities-1");
    cx.run_until_parked();

    page.read_with(cx, |page, cx| assert_eq!(page.field.read(cx).text(), "Pau"));
    assert!(cx.debug_bounds("cities-0").is_none());
    // The field kept the focus, so typing goes on.
    cx.simulate_input("x");
    page.read_with(cx, |page, cx| {
        assert_eq!(page.field.read(cx).text(), "Paux");
    });
}

#[gpui::test]
fn a_row_is_a_pressable(cx: &mut TestAppContext) {
    check(
        cx,
        "ListBoxOption",
        |id| id,
        |id, label, disabled, clicks| {
            let look = Look {
                trailing: gpui::black(),
                radius: 0.0,
                height: ITEM,
                start: ITEM_PADDING,
                end: ITEM_PADDING,
                gap: ITEM_PADDING,
                text: TEXT,
                label: gpui::black(),
                icons: gpui::black(),
                fill: None,
                ring: gpui::black(),
            };
            let mut row = Row::new(label);
            row.disabled = disabled;
            row.on_click = Some(Rc::new(move |_, _, _| clicks.add()));
            row.draw(id.into(), Role::ListBoxOption, &look)
                .into_any_element()
        },
    );
}
