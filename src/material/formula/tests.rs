#![allow(clippy::unwrap_used, clippy::panic, reason = "tests")]

use gpui::Hsla;
use ratex_types::color::Color;

use super::{MAX_TEX, readable, render};

fn draws(tex: &str) -> bool {
    render(tex, true, 18.0, Color::BLACK, 2.0).is_some()
}

#[test]
fn school_and_university_formulas_are_drawn() {
    for tex in [
        r"\frac{-b \pm \sqrt{b^2-4ac}}{2a}",
        r"\sum_{k=1}^{n} k^2",
        r"\int_0^{+\infty} e^{-x^2}\,dx",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\begin{cases} 2x+y=1 \\ x-y=2 \end{cases}",
        r"\vec{F} = m\vec{a}",
        r"\ce{2H2 + O2 -> 2H2O}",
    ] {
        assert!(draws(tex), "{tex}");
    }
}

#[test]
fn the_baseline_and_the_color_are_those_asked() {
    let red = Color {
        g: 0.0,
        b: 0.0,
        ..Color::WHITE
    };
    let raster = render("x", false, 20.0, red, 2.0).unwrap();
    // `x` sits on the baseline: its ascent is its whole height but the margin.
    let inner = raster.pixels.height() as f32 / raster.scale - 2.0 * raster.margin;
    assert!(
        (inner - raster.ascent).abs() < 1.5,
        "{inner} {}",
        raster.ascent
    );
    let inked: Vec<_> = raster.pixels.pixels().filter(|p| p.0[3] > 200).collect();
    assert!(!inked.is_empty());
    assert!(inked.iter().all(|p| p.0[0] > 200 && p.0[1] < 50));
    let _ = Hsla::default();
}

#[test]
fn hostile_sources_end_quickly_and_draw_nothing_huge() {
    let nest = |open: &str, close: &str| open.repeat(250) + "x" + &close.repeat(250);
    let cases = [
        nest(r"\sqrt{", "}"),
        nest("{", "}"),
        nest("x^{", "}"),
        nest(r"\left(", r"\right)"),
        r"\def\a{\a}\a".into(),
        r"\def\a{xxxxxxxxxx}\def\b{\a\a\a\a\a\a\a\a\a\a}\def\c{\b\b\b\b\b\b\b\b\b\b}\def\d{\c\c\c\c\c\c\c\c\c\c}\d".into(),
        r"\rule{100000000em}{100000000em}".into(),
        r"a\kern100000000em b".into(),
        r"\frac{1}{".into(),
        "x+".repeat(MAX_TEX / 2),
        r"\href{javascript:alert(1)}{x}\includegraphics{/etc/passwd}".into(),
    ];
    for tex in &cases {
        let started = std::time::Instant::now();
        // As on a background thread, whose stack is small.
        let owned = tex.clone();
        let drawn = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || {
                render(&owned, true, 18.0, Color::BLACK, 3.0).map(|r| r.pixels.dimensions())
            })
            .unwrap()
            .join()
            .unwrap();
        assert!(started.elapsed().as_secs() < 3, "{tex}");
        assert!(drawn.is_none_or(|(w, h)| w <= 4096 && h <= 4096), "{tex}");
    }
}

#[test]
fn a_source_is_made_readable() {
    assert_eq!(readable(r"\frac{a}{b} \leq \pi"), "(a)/(b) ≤ π");
    assert_eq!(readable(r"\sqrt{x^2}"), "√ (x^2)");
    assert_eq!(readable(r"\begin{cases} x \\ y \end{cases}"), "x ; y");
}
