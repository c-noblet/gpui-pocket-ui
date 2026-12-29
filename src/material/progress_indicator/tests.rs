use super::*;
use crate::material::conformance::node;
use crate::test_support::{open, tree};
use gpui::{Context, Render, TestAppContext};

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(240.0))
            .flex()
            .flex_col()
            .child(LinearProgressIndicator::new("upload", "Upload").progress(0.6))
            .child(LinearProgressIndicator::new("search", "Searching"))
            .child(CircularProgressIndicator::new("sync", "Sync").progress(2.0))
            .child(CircularProgressIndicator::new("wait", "Waiting"))
    }
}

#[gpui::test]
fn a_screen_reader_gets_the_label_and_the_percentage(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, |_, _| Page);
    let bar = cx.debug_bounds("upload").unwrap();
    assert_eq!(bar.size, size(px(240.0), px(THICKNESS)));
    assert_eq!(
        cx.debug_bounds("sync").unwrap().size,
        size(px(DIAMETER), px(DIAMETER))
    );

    let nodes = tree(cx);
    for label in ["Upload", "Searching", "Sync", "Waiting"] {
        assert_eq!(node(&nodes, label)["role"], "ProgressIndicator", "{label}");
    }
    assert_eq!(node(&nodes, "Upload")["numeric_value"], 60.0);
    assert_eq!(node(&nodes, "Upload")["max_numeric_value"], 100.0);
    assert_eq!(node(&nodes, "Sync")["numeric_value"], 100.0);
    assert!(node(&nodes, "Searching")["numeric_value"].is_null());
}

#[test]
fn the_track_of_a_bar_leaves_a_gap_after_the_indicator() {
    let (active, track) = spans(Some(0.5), 0.0, 0.02);
    assert_eq!((active, track), (vec![(0.0, 0.5)], vec![(0.52, 1.0)]));
    assert_eq!(spans(Some(0.0), 0.0, 0.02), (vec![], vec![(0.0, 1.0)]));
    assert_eq!(spans(Some(1.0), 0.0, 0.02), (vec![(0.0, 1.0)], vec![]));
}

#[test]
fn a_bar_without_a_value_moves_and_never_overlaps_its_track() {
    let mut drawn = 0_u8;
    for step in 0..100_u8 {
        let (active, track) = spans(None, f32::from(step) / 100.0, 0.02);
        drawn += u8::from(!active.is_empty());
        for (from, to) in &active {
            assert!(
                track.iter().all(|(a, b)| b <= from || a >= to),
                "{step}: {active:?} {track:?}"
            );
        }
    }
    assert!(drawn > 90, "{drawn}");
}

#[test]
fn the_arcs_of_a_circle_fit_in_one_turn() {
    for step in 0..100_u8 {
        let ((start, sweep), track) = arcs(None, f32::from(step) / 100.0);
        assert!((36.0..=313.3).contains(&sweep), "{step}: {sweep}");
        if let Some((from, rest)) = track {
            assert!(from >= start + sweep && sweep + rest < 360.0);
        }
    }
    assert_eq!(arcs(Some(0.25), 0.0).0, (0.0, 90.0));
    assert_eq!(arcs(Some(1.0), 0.0).1, None);
}

#[test]
fn the_easing_goes_from_0_to_1() {
    assert_eq!(bezier(STANDARD, 0.0), 0.0);
    assert_eq!(bezier(STANDARD, 1.0), 1.0);
    assert!(bezier(STANDARD, 0.5) > 0.8);
    assert!(bezier(ACCELERATE, 0.5) < 0.3);
}
