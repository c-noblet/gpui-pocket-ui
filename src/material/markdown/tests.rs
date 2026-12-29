#![allow(clippy::arithmetic_side_effects, reason = "test positions and counts")]
#![allow(clippy::unwrap_used, clippy::panic, reason = "tests")]

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Context, Entity, Modifiers, Pixels, Point, TestAppContext, TouchPhase, VisualTestContext,
    Window, div, point, prelude::*, px,
};
use serde_json::Value;

use super::Markdown;
use super::parse::{Document, MAX_BYTES, MAX_COLUMNS, MAX_DEPTH, Node, is_allowed};
use super::select::{Pos, Selection, plain_text};
use crate::test_support::{open, press, swipe, touch, touch_tap, tree};

const LESSON: &str = "\
# Les fractions

Une **fraction** écrit un *partage* en `a/b`, voir [le cours](https://example.org/f).

## Étapes

1. Lire le dénominateur.
2. Compter :
   - les parts prises ;
   - les parts totales.

> Le dénominateur n'est jamais nul.

```rust
let half = 1.0 / 2.0;
```

| Écriture | Valeur | Lecture | Décimal | Pourcentage | Remarque |
|---|---|---|---|---|---|
| 1/2 | un demi | la moitié | 0,5 | 50 % | la plus courante |

- [x] fait
- [ ] à faire

---

Fin.
";

fn parsed(text: &str) -> Document {
    let mut document = Document::default();
    document.set(text);
    document
}

fn all_text(document: &Document) -> String {
    let last = document.blocks.len() - 1;
    let mut leaves = Vec::new();
    document.blocks[last].node.leaves(&mut leaves);
    let leaf = leaves.last().unwrap();
    let everything = Selection {
        anchor: Pos::default(),
        head: Pos {
            block: last,
            leaf: leaf.id,
            offset: leaf.text.len(),
        },
    };
    plain_text(&document.blocks, &everything)
}

fn depth(node: &Node) -> usize {
    match node {
        #[cfg(any(feature = "math", feature = "mermaid"))]
        Node::Drawn(_) => 0,
        Node::Quote(nodes) => 1 + nodes.iter().map(depth).max().unwrap_or(0),
        Node::List { items, .. } => {
            2 + items
                .iter()
                .flat_map(|item| &item.nodes)
                .map(depth)
                .max()
                .unwrap_or(0)
        }
        Node::Paragraph(_)
        | Node::Heading(..)
        | Node::Code(_)
        | Node::Table { .. }
        | Node::Rule => 0,
    }
}

#[test]
fn a_lesson_parses_and_copies_as_plain_text() {
    let document = parsed(LESSON);
    let text = all_text(&document);
    assert!(
        text.starts_with("Les fractions\n\nUne fraction écrit un partage en a/b, voir le cours.")
    );
    assert!(
        text.contains("Lire le dénominateur.\nCompter :\nles parts prises ;\nles parts totales.")
    );
    assert!(text.contains("let half = 1.0 / 2.0;"));
    assert!(text.contains("Écriture\tValeur\tLecture"));
    assert!(text.contains("\n1/2\tun demi"));
    assert!(!text.contains("**") && !text.contains("https://"));
}

#[test]
fn html_is_text_and_an_image_is_its_alternative_text() {
    let document =
        parsed("<script>alert(1)</script>\n\nA <b>bold</b> ![a cat](https://x.org/c.png)");
    assert_eq!(
        all_text(&document),
        "<script>alert(1)</script>\n\nA <b>bold</b> a cat"
    );
}

#[test]
fn only_web_and_mail_links_are_links() {
    for good in ["http://a.fr", "HTTPS://a.fr", "mailto:a@b.fr"] {
        assert!(is_allowed(good), "{good}");
    }
    for bad in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "intent://x",
        "//a.fr",
        "a.md",
        " https://a.fr",
        "",
    ] {
        assert!(!is_allowed(bad), "{bad}");
    }
    let document = parsed("[a](javascript:alert(1)) [b](https://b.fr) <c@d.fr>");
    let Node::Paragraph(text) = &document.blocks[0].node else {
        panic!("not a paragraph");
    };
    let urls: Vec<_> = text.links.iter().map(|l| l.url.as_str()).collect();
    assert_eq!(urls, ["https://b.fr"]);
    assert!(text.text.starts_with("a b "));
}

#[test]
fn hostile_nesting_and_size_are_bounded() {
    let started = Instant::now();
    let hostile = [
        format!("{}x", "> ".repeat(100_000)),
        format!("{}x", "- ".repeat(100_000)),
        format!("{}x{}", "*".repeat(50_000), "*".repeat(50_000)),
        format!("{}x{}", "[".repeat(50_000), "](u)".repeat(50_000)),
        format!(
            "{}\n{}\n{}",
            "|a".repeat(5_000),
            "|-".repeat(5_000),
            "|a\n".repeat(5_000)
        ),
        (1..400)
            .map(|n| format!("{}- x\n", "  ".repeat(n)))
            .collect(),
    ];
    for text in &hostile {
        let document = parsed(text);
        for block in &document.blocks {
            assert!(depth(&block.node) <= MAX_DEPTH);
            if let Node::Table { rows, .. } = &block.node {
                assert!(rows.iter().all(|row| row.len() <= MAX_COLUMNS));
            }
        }
    }
    let long = parsed(&"é".repeat(MAX_BYTES));
    assert!(long.truncated);
    assert!(long.source().len() <= MAX_BYTES);
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
}

/// The same blocks, whatever the pieces.
#[test]
fn a_streamed_text_parses_like_a_whole_one() {
    let extra =
        "\n\n1. a\n\n2. b\n\n   c\n\nTitle\n---\n\n<div>\nx\n\ny\n\n[ref]\n\n[ref]: https://r.fr\n";
    let source = format!("{LESSON}{extra}");
    for size in [1, 3, 17] {
        let chars: Vec<char> = source.chars().collect();
        let mut streamed = Document::default();
        for piece in chars.chunks(size) {
            streamed.append(&piece.iter().collect::<String>());
        }
        assert_eq!(streamed.blocks, parsed(&source).blocks, "pieces of {size}");
    }
}

#[test]
fn appending_leaves_the_start_alone() {
    let mut document = parsed("one\n\ntwo\n\nthree\n\n");
    assert_eq!(document.append("four"), 1);
    assert_eq!(document.blocks.len(), 4);
}

struct Page {
    markdown: Entity<Markdown>,
    width: f32,
}

impl gpui::Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("page")
            .w(px(self.width))
            .h(px(700.0))
            .overflow_y_scroll()
            .child(self.markdown.clone())
    }
}

fn page(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Context<Markdown>) -> Markdown + 'static,
) -> (Entity<Markdown>, &mut VisualTestContext) {
    let (page, cx) = open(cx, |_, cx| Page {
        markdown: cx.new(build),
        width: 360.0,
    });
    let markdown = page.read_with(cx, |page, _| page.markdown.clone());
    (markdown, cx)
}

fn with(text: &'static str) -> impl FnOnce(&mut Context<Markdown>) -> Markdown {
    move |cx| Markdown::new("md", cx).with_text(text)
}

/// The middle of the line at a place in the text.
fn at(
    markdown: &Entity<Markdown>,
    cx: &mut VisualTestContext,
    block: usize,
    leaf: usize,
    offset: usize,
) -> Point<Pixels> {
    let (at, line) = markdown
        .read_with(cx, |m, _| {
            m.caret(Pos {
                block,
                leaf,
                offset,
            })
        })
        .expect("not on screen");
    point(at.x + px(2.0), at.y + line / 2.0)
}

fn hold(cx: &mut VisualTestContext, position: Point<Pixels>) {
    touch(cx, TouchPhase::Started, position);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
}

fn selected(markdown: &Entity<Markdown>, cx: &mut VisualTestContext) -> String {
    markdown.read_with(cx, |m, _| m.selected_text())
}

#[gpui::test]
fn a_long_press_takes_a_word_and_grows_across_blocks(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with("# Grand titre\n\nalpha beta\n\ngamma delta"));
    let from = at(&markdown, cx, 1, 0, 1);
    hold(cx, from);
    assert_eq!(selected(&markdown, cx), "alpha");
    let to = at(&markdown, cx, 2, 0, 7);
    touch(cx, TouchPhase::Moved, to);
    touch(cx, TouchPhase::Ended, to);
    cx.run_until_parked();
    assert!(selected(&markdown, cx).starts_with("alpha beta\n\ngamma "));

    // The end handle moves the end, up to the start of the text's first word.
    let handle = markdown
        .read_with(cx, |m, _| m.handles_shown[0])
        .expect("no handle");
    let grab = handle.knob.center();
    let target = at(&markdown, cx, 0, 0, 0);
    let by = target - at(&markdown, cx, 1, 0, 0);
    touch(cx, TouchPhase::Started, grab);
    touch(cx, TouchPhase::Moved, grab + point(px(0.0), by.y));
    touch(cx, TouchPhase::Ended, grab + point(px(0.0), by.y));
    cx.run_until_parked();
    assert!(
        selected(&markdown, cx).starts_with("Grand titre\n\nalpha beta"),
        "{}",
        selected(&markdown, cx)
    );

    touch_tap(cx, "markdown-copy");
    cx.run_until_parked();
    let copied = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .unwrap();
    assert!(copied.starts_with("Grand titre"));
    assert_eq!(selected(&markdown, cx), "");
}

#[gpui::test]
fn select_all_and_copy_work_by_keys_and_a_tap_drops_the_selection(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with("one two\n\n- three"));
    let word = at(&markdown, cx, 0, 0, 1);
    hold(cx, word);
    touch(cx, TouchPhase::Ended, word);
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-a ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("one two\n\nthree"));

    hold(cx, word);
    touch(cx, TouchPhase::Ended, word);
    cx.run_until_parked();
    cx.simulate_click(point(px(300.0), px(600.0)), Modifiers::none());
    assert_eq!(selected(&markdown, cx), "");
}

#[gpui::test]
fn a_swipe_over_the_text_selects_nothing(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with("one two three"));
    let from = at(&markdown, cx, 0, 0, 1);
    swipe(cx, from, px(-100.0));
    cx.run_until_parked();
    assert_eq!(selected(&markdown, cx), "");
}

#[gpui::test]
fn a_link_opens_by_finger_and_by_enter(cx: &mut TestAppContext) {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let log = opened.clone();
    let (markdown, cx) = page(cx, move |cx| {
        Markdown::new("md", cx)
            .with_text("Voir [ici](https://a.fr) et [là](https://b.fr).")
            .on_link(move |url, _, _| log.borrow_mut().push(url.to_owned()))
    });
    touch_tap(cx, "link-0-0-0");
    assert_eq!(*opened.borrow(), ["https://a.fr"]);
    cx.update(|window, cx| window.focus_next(cx));
    press(cx, "enter");
    assert_eq!(opened.borrow().len(), 2);
    assert_eq!(selected(&markdown, cx), "");
}

#[gpui::test]
fn the_system_opens_a_link_by_default(cx: &mut TestAppContext) {
    let (_, cx) = page(cx, with("[ici](https://a.fr)"));
    touch_tap(cx, "link-0-0-0");
    assert_eq!(cx.opened_url().as_deref(), Some("https://a.fr"));
}

fn nodes(cx: &mut VisualTestContext, role: &str) -> Vec<Value> {
    tree(cx)
        .into_iter()
        .filter(|node| node["role"] == role)
        .collect()
}

fn labels(cx: &mut VisualTestContext, role: &str) -> Vec<String> {
    let mut found: Vec<String> = nodes(cx, role)
        .iter()
        .filter_map(|node| node["label"].as_str().map(str::to_owned))
        .collect();
    found.sort();
    found
}

#[gpui::test]
fn headings_lists_links_and_tables_are_named(cx: &mut TestAppContext) {
    let (_, cx) = page(cx, with(LESSON));
    assert_eq!(
        labels(cx, "Heading"),
        ["Les fractions, heading level 1", "Étapes, heading level 2"]
    );
    assert_eq!(labels(cx, "Link"), ["le cours, link"]);
    assert_eq!(
        labels(cx, "List"),
        ["list, items 2", "list, items 2", "list, items 2"]
    );
    let paragraphs = labels(cx, "Paragraph");
    for said in [
        "1. Lire le dénominateur.",
        "bullet, les parts prises ;",
        "done, fait",
        "to do, à faire",
    ] {
        assert!(
            paragraphs.iter().any(|label| label == said),
            "{said}: {paragraphs:?}"
        );
    }
    assert_eq!(labels(cx, "Table"), ["table, rows 1"]);
    assert!(labels(cx, "Cell").contains(&"Valeur: un demi".to_owned()));
    assert_eq!(labels(cx, "ColumnHeader").len(), 6);
}

#[gpui::test]
fn a_wide_table_scrolls_sideways_by_finger_and_keys(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with(LESSON));
    let offsets = |visual: &mut VisualTestContext| {
        markdown.read_with(visual, |m, _| {
            m.scrolls
                .values()
                .map(|s| (s.offset().x, s.max_offset().x))
                .collect::<Vec<_>>()
        })
    };
    let (_, room) = offsets(cx)[1];
    assert!(room > px(100.0), "{:?}", offsets(cx));
    // Tab: the link, the code, the table.
    for _ in 0..3 {
        cx.update(|window, cx| window.focus_next(cx));
    }
    cx.run_until_parked();
    press(cx, "right");
    assert!(offsets(cx)[1].0 < px(0.0), "{:?}", offsets(cx));
}

#[gpui::test]
fn a_long_line_stays_in_the_width_and_grows_with_text(cx: &mut TestAppContext) {
    let long = "Anticonstitutionnellement".repeat(6);
    let text: &'static str = Box::leak(format!("{long}\n\nfin").into_boxed_str());
    let (markdown, cx) = page(cx, with(text));
    let bottom = |visual: &mut VisualTestContext| {
        markdown.read_with(visual, |m, _| {
            let bounds = m.drawn[&(0, 0)].layout.bounds();
            assert!(bounds.right() <= px(360.0), "{bounds:?}");
            bounds.size.height
        })
    };
    let small = bottom(cx);
    cx.update(|window, _| {
        window.set_rem_size(px(32.0));
        window.refresh();
    });
    cx.run_until_parked();
    assert!(bottom(cx) > small);
}

#[gpui::test]
fn an_app_may_draw_images(cx: &mut TestAppContext) {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    let (_, cx) = page(cx, move |cx| {
        Markdown::new("md", cx)
            .with_text("![un chat](https://x.org/c.png)")
            .pictures(move |url, alt, _, _| {
                log.borrow_mut().push((url.to_owned(), alt.to_owned()));
                Some(
                    div()
                        .debug_selector(|| "picture".into())
                        .h(px(10.0))
                        .into_any_element(),
                )
            })
    });
    assert!(cx.debug_bounds("picture").is_some());
    assert_eq!(
        asked.borrow()[0],
        ("https://x.org/c.png".to_owned(), "un chat".to_owned())
    );
}

#[gpui::test]
fn a_scrolling_text_lays_out_only_what_is_in_view(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, |cx| {
        let text: String = (0..2000).map(|n| format!("Paragraphe {n}.\n\n")).collect();
        Markdown::new("md", cx).scrolling().with_text(&text)
    });
    let drawn = markdown.read_with(cx, |m, _| m.drawn.len());
    assert!(drawn > 0 && drawn < 100, "{drawn}");
    markdown.update(cx, |m, cx| m.append("Encore.", cx));
    cx.run_until_parked();
    assert_eq!(markdown.read_with(cx, |m, _| m.document.blocks.len()), 2001);
}

#[gpui::test]
fn appending_keeps_a_selection_it_does_not_touch(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with("alpha\n\nbeta"));
    let word = at(&markdown, cx, 0, 0, 1);
    hold(cx, word);
    touch(cx, TouchPhase::Ended, word);
    cx.run_until_parked();
    markdown.update(cx, |m, cx| m.append(" gamma\n\ndelta", cx));
    cx.run_until_parked();
    assert_eq!(selected(&markdown, cx), "alpha");
}

const READINGS: &str = "{日本語|にほんご}を **{勉強|べんきょう}** する。`{a|b}` [{本|ほん}](https://example.org/h) {oops";

#[test]
fn readings_leave_only_the_base_in_the_text_and_its_copy() {
    let document = parsed(READINGS);
    assert_eq!(all_text(&document), "日本語を 勉強 する。{a|b} 本 {oops");
    let Node::Paragraph(text) = &document.blocks[0].node else {
        panic!("paragraph expected");
    };
    let of = |range: &std::ops::Range<usize>| &text.text[range.clone()];
    let groups: Vec<_> = text.groups.iter().map(|g| of(&g.range)).collect();
    assert_eq!(groups, ["日本語", "勉強", "本"]);
    assert_eq!(of(&text.marks[0].0), "勉強");
    assert_eq!(of(&text.links[0].range), "本");
}

#[gpui::test]
fn a_text_with_readings_is_selected_and_said_once(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with(READINGS));
    let said = format!("{:?}", tree(cx));
    assert!(said.contains("にほんごを べんきょう する"), "{said}");
    assert!(!said.contains("日本語"), "{said}");

    let start = at(&markdown, cx, 0, 0, 0);
    cx.simulate_event(gpui::MouseDownEvent {
        position: start + point(px(2.0), px(0.0)),
        button: gpui::MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    cx.run_until_parked();
    let selected = cx.update(|_, app| markdown.read(app).selected_text());
    assert!(
        !selected.is_empty() && "日本語を ".starts_with(&selected),
        "{selected:?}"
    );
}

#[cfg(feature = "math")]
const FORMULAS: &str = "Pour $x^2 \\leq {a|b}$ on a :\n\n$$\\frac{1}{2}$$\n\nFin $\\frac{1}{$ là.";

#[cfg(feature = "math")]
#[test]
fn a_formula_is_copied_as_its_source() {
    let document = parsed(FORMULAS);
    assert!(matches!(document.blocks[1].node, Node::Drawn(_)));
    let text = all_text(&document);
    assert_eq!(
        text,
        "Pour $x^2 \\leq {a|b}$ on a :\n\n$$\\frac{1}{2}$$\n\nFin $\\frac{1}{$ là."
    );
}

#[cfg(feature = "math")]
#[gpui::test]
fn formulas_are_drawn_once_rendered_and_said_readably(cx: &mut TestAppContext) {
    let (markdown, cx) = page(cx, with(FORMULAS));
    cx.run_until_parked();
    let said = format!("{:?}", tree(cx));
    assert!(said.contains("x^2 ≤"), "{said}");
    assert!(said.contains("(1)/(2)"), "{said}");

    // A drawn formula takes its own width, not that of its source: the text after it moves.
    let narrow = cx.update(|_, app| {
        let drawn = &markdown.read(app).drawn;
        drawn[&(0, 0)].layout.position_for_index(22).unwrap()
    });
    let wide = cx.update(|_, app| {
        let drawn = &markdown.read(app).drawn;
        drawn[&(0, 0)].layout.position_for_index(5).unwrap()
    });
    assert!(narrow.x > wide.x);
}

#[cfg(feature = "mermaid")]
#[test]
fn a_mermaid_block_of_a_drawn_kind_is_a_diagram_and_any_other_is_code() {
    let blocks = parsed("```mermaid\nflowchart TD\n a[$x$ {b|c}] --> d\n```").blocks;
    let [
        super::parse::Block {
            node: Node::Drawn(rich),
            ..
        },
    ] = blocks.as_slice()
    else {
        panic!("{blocks:?}");
    };
    assert!(rich.text.starts_with("flowchart TD\n a[$x$ {b|c}]"));

    let other = parsed("```mermaid\nmindmap\n  root\n```").blocks;
    assert!(
        matches!(
            other.as_slice(),
            [super::parse::Block {
                node: Node::Code(_),
                ..
            }]
        ),
        "{other:?}"
    );
}
