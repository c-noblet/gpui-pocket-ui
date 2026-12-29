#![allow(clippy::unwrap_used, reason = "tests")]
#![allow(clippy::arithmetic_side_effects, reason = "test positions and counts")]

use gpui::{Context, Render, TestAppContext, Window, div, prelude::*, px};

use super::{MAX_PART, Piece, Ruby, pieces};
use crate::test_support::{open, tree};

fn plain_and_groups(source: &str) -> Vec<(String, String)> {
    pieces(source)
        .into_iter()
        .map(|piece| match piece {
            Piece::Plain(text) => (text.to_owned(), String::new()),
            Piece::Group { base, reading, .. } => (base.to_owned(), reading.to_owned()),
        })
        .collect()
}

#[test]
fn both_brace_forms_are_groups() {
    for source in ["{漢字|かんじ}を", "{{漢字|かんじ}}を"] {
        assert_eq!(
            plain_and_groups(source),
            [
                ("漢字".into(), "かんじ".into()),
                ("を".into(), String::new())
            ]
        );
    }
}

#[test]
fn malformed_groups_stay_as_written() {
    let long = "a".repeat(MAX_PART + 1);
    let sources = [
        "{漢字|}",
        "{|かんじ}",
        "{oops",
        "{x | x > 0}",
        "{a|b|c}",
        "{{a|b}",
        &format!("{{{long}|b}}"),
    ];
    for source in sources {
        let out: String = plain_and_groups(source)
            .into_iter()
            .map(|(text, reading)| {
                // `{{a|b}` holds a well formed group after its first brace.
                assert!(reading.is_empty() || source == "{{a|b}", "{source}");
                text
            })
            .collect();
        assert!(source == "{{a|b}" || out == source, "{source} -> {out}");
    }
}

#[test]
fn hostile_braces_are_read_once() {
    let source = "{".repeat(200_000) + &"{a|".repeat(50_000);
    let started = std::time::Instant::now();
    assert_eq!(pieces(&source).len(), 1);
    assert!(started.elapsed().as_secs() < 2);
}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let source = "{漢字|かんじ}を{読|よ}む。".repeat(8);
        div().w(px(200.0)).child(Ruby::parse("phrase", &source))
    }
}

#[gpui::test]
fn a_group_is_copied_as_its_base_and_said_as_its_reading(cx: &mut TestAppContext) {
    let ruby = Ruby::new("word", "漢字", "かんじ").then("を");
    assert_eq!(ruby.base_text(), "漢字を");
    assert_eq!(ruby.spoken(), "かんじを");

    let (_, cx) = open(cx, |_, _| Page);
    let said = format!("{:?}", tree(cx));
    assert!(said.contains("かんじをよむ。かんじ"), "{said}");
    assert!(!said.contains("漢字"), "{said}");
}

#[gpui::test]
fn it_wraps_and_grows_with_the_text(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page);
    let small = cx.debug_bounds("ruby").unwrap().size;
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    let large = cx.debug_bounds("ruby").unwrap().size;

    assert!(small.width <= px(200.0) && large.width <= px(200.0));
    assert!(small.height > px(40.0), "one line only: {small:?}");
    assert!(large.height > small.height * 1.8, "{small:?} {large:?}");
}
