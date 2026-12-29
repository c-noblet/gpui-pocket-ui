//! A formula written in LaTeX, as KaTeX reads it: rendered to an image in the color of the text,
//! and made readable for a screen reader.
// Geometry in floats.
#![allow(clippy::arithmetic_side_effects, reason = "pixel arithmetic")]

use gpui::{App, Hsla, Pixels, Rgba};
use ratex_layout::{LayoutOptions, layout, to_display_list};
use ratex_render::{RenderOptions, render_to_png};
use ratex_types::color::Color;
use ratex_types::math_style::MathStyle;

use super::drawing::{self, MAX_PIXELS, MAX_SIDE, Raster, State};

/// A longer source is shown as written.
pub(crate) const MAX_TEX: usize = 2_000;
/// The KaTeX fonts look smaller than the text around at the same size.
const SIZE: f32 = 1.15;
/// Blank around the formula, for what leans out of its box, against the size.
const MARGIN: f32 = 0.15;

/// The formula `tex`, `font_size` pixels of text around it, on its own line when `block`.
pub(crate) fn request(
    tex: &str,
    block: bool,
    font_size: Pixels,
    color: Hsla,
    scale: f32,
    cx: &mut App,
) -> State {
    if tex.len() > MAX_TEX {
        return State::Failed;
    }
    let em = f32::from(font_size) * SIZE;
    let color = Rgba::from(color);
    let key = format!("math {block} {em} {scale} {color:?} {tex}");
    let tex = tex.to_owned();
    let color = Color {
        r: color.r,
        g: color.g,
        b: color.b,
        a: color.a,
    };
    drawing::request(key, move || render(&tex, block, em, color, scale), cx)
}

/// `None` when the engine cannot draw it, or it would be too large.
#[expect(
    clippy::cast_possible_truncation,
    reason = "sizes in ems, far inside f32"
)]
fn render(tex: &str, block: bool, em: f32, color: Color, scale: f32) -> Option<Raster> {
    let nodes = ratex_parser::parse(tex).ok()?;
    let style = if block {
        MathStyle::Display
    } else {
        MathStyle::Text
    };
    let options = LayoutOptions {
        style,
        color,
        ..Default::default()
    };
    let list = to_display_list(&layout(&nodes, &options));

    let margin = (em * MARGIN).ceil();
    let device = |ems: f64| (ems as f32 * em + 2.0 * margin) * scale;
    let (wide, high) = (device(list.width), device(list.height + list.depth));
    let side = MAX_SIDE as f32;
    let fits = wide.is_finite()
        && high.is_finite()
        && wide <= side
        && high <= side
        && wide * high <= MAX_PIXELS as f32;
    if !fits || list.items.is_empty() {
        return None;
    }
    let painting = RenderOptions {
        font_size: em,
        padding: margin,
        background_color: Color {
            a: 0.0,
            ..Color::WHITE
        },
        device_pixel_ratio: scale,
        ..Default::default()
    };
    let png = render_to_png(&list, &painting).ok()?;
    let pixels = image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?;
    Some(Raster {
        pixels: pixels.into_rgba8(),
        scale,
        margin,
        ascent: list.height as f32 * em,
    })
}

/// Commands and the character a screen reader has a name for.
const SYMBOLS: &[(&str, &str)] = &[
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("varepsilon", "ε"),
    ("theta", "θ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("pi", "π"),
    ("rho", "ρ"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("phi", "φ"),
    ("varphi", "φ"),
    ("psi", "ψ"),
    ("omega", "ω"),
    ("Gamma", "Γ"),
    ("Delta", "Δ"),
    ("Sigma", "Σ"),
    ("Omega", "Ω"),
    ("pm", "±"),
    ("mp", "∓"),
    ("times", "×"),
    ("div", "÷"),
    ("cdot", "·"),
    ("leq", "≤"),
    ("le", "≤"),
    ("geq", "≥"),
    ("ge", "≥"),
    ("neq", "≠"),
    ("ne", "≠"),
    ("approx", "≈"),
    ("equiv", "≡"),
    ("sim", "∼"),
    ("infty", "∞"),
    ("sum", "∑"),
    ("prod", "∏"),
    ("int", "∫"),
    ("iint", "∬"),
    ("oint", "∮"),
    ("partial", "∂"),
    ("nabla", "∇"),
    ("to", "→"),
    ("rightarrow", "→"),
    ("longrightarrow", "→"),
    ("Rightarrow", "⇒"),
    ("implies", "⇒"),
    ("iff", "⇔"),
    ("forall", "∀"),
    ("exists", "∃"),
    ("in", "∈"),
    ("notin", "∉"),
    ("subset", "⊂"),
    ("cup", "∪"),
    ("cap", "∩"),
    ("emptyset", "∅"),
    ("angle", "∠"),
    ("triangle", "△"),
    ("circ", "°"),
    ("cdots", "…"),
    ("ldots", "…"),
    ("dots", "…"),
    ("mid", "|"),
    ("hbar", "ℏ"),
];

/// Commands that only say how to draw, whose argument, if any, is read as it is.
const SILENT: &[&str] = &[
    "left",
    "right",
    "mathrm",
    "mathbf",
    "mathbb",
    "mathcal",
    "text",
    "textbf",
    "operatorname",
    "boxed",
    "displaystyle",
    "quad",
    "qquad",
    "limits",
    "begin",
    "end",
    "big",
    "Big",
    "bigg",
];

/// The source of a formula with its commands turned into characters, so that a screen reader
/// reads something closer to it. It is not a spoken form of mathematics.
pub(crate) fn readable(tex: &str) -> String {
    let mut out = String::new();
    let mut chars = tex.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let mut name = String::new();
                while let Some(next) = chars.next_if(char::is_ascii_alphabetic) {
                    name.push(next);
                }
                if name.is_empty() {
                    // `\\` ends a row; `\,` and the like are spaces.
                    out.push_str(if chars.next() == Some('\\') {
                        "; "
                    } else {
                        " "
                    });
                } else if let Some((_, said)) = SYMBOLS.iter().find(|(n, _)| *n == name) {
                    out.push_str(said);
                } else if name == "frac" || name == "binom" {
                    out.push(' ');
                } else if name == "sqrt" {
                    out.push('√');
                } else if name == "begin" || name == "end" {
                    // The name of the environment is not read.
                    while chars.next().is_some_and(|next| next != '}') {}
                } else if !SILENT.contains(&name.as_str()) {
                    out.push_str(&name);
                }
                out.push(' ');
            }
            // Groups are read as parentheses, so that a fraction keeps its two parts.
            '{' => out.push('('),
            '}' => {
                out.push(')');
                if chars.peek() == Some(&'{') {
                    out.push('/');
                }
            }
            '&' => out.push(' '),
            other => out.push(other),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests;
