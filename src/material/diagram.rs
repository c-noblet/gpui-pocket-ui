//! A Mermaid diagram, drawn by `merman` as SVG in the colors of the theme and painted to an
//! image. The kinds drawn are [`KINDS`]; any other shows as code.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui::{App, Hsla, Rgba};
use merman::svg::{RenderResourcePolicy, SvgPipeline};
use merman::{OperationControl, RenderOutput, RenderRequest, Renderer, SvgEnvironment, SvgRequest};
use resvg::{tiny_skia, usvg};

use super::drawing::{self, MAX_SIDE, Raster, State};
use crate::theme::Colors;

/// A longer source shows as code.
pub(crate) const MAX_SOURCE: usize = 8_000;
/// The first word of the diagrams drawn. `mindmap` is left out: its labels were cut.
pub(crate) const KINDS: [&str; 13] = [
    "flowchart",
    "graph",
    "sequenceDiagram",
    "classDiagram",
    "stateDiagram",
    "stateDiagram-v2",
    "erDiagram",
    "journey",
    "gantt",
    "pie",
    "timeline",
    "quadrantChart",
    "gitGraph",
];
/// How long the engine may work on one diagram.
const DEADLINE: Duration = Duration::from_secs(2);
/// Diagrams are large, and a page may hold several.
const MOST_PIXELS: u32 = 1536 * 1024;
/// An image made smaller than this to fit the pixel bound would be unreadable.
const LEAST_SHARPNESS: f32 = 0.35;

/// Where the YAML front matter of a source ends.
fn front_matter(source: &str) -> usize {
    let Some(rest) = source.strip_prefix("---\n") else {
        return 0;
    };
    rest.find("\n---\n")
        .map_or(0, |end| end.saturating_add("---\n\n---\n".len()))
}

/// Whether `source` is a diagram of a kind that is drawn.
pub(crate) fn is_drawn(source: &str) -> bool {
    let body = source.get(front_matter(source)..).unwrap_or_default();
    let first = body
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with("%%"))
        .and_then(|line| line.split_whitespace().next());
    source.len() <= MAX_SOURCE && first.is_some_and(|word| KINDS.contains(&word))
}

fn hex(color: Hsla) -> String {
    let Rgba { r, g, b, .. } = Rgba::from(color);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a channel in 0..=1"
    )]
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

/// The hues of a pie, before they repeat.
const PIE_HUES: u8 = 8;
/// Above the 4.5:1 that text asks, to stay there once rounded to bytes.
const PIE_CONTRAST: f32 = 4.8;

/// The relative luminance of WCAG.
fn luminance(color: Hsla) -> f32 {
    let Rgba { r, g, b, .. } = Rgba::from(color);
    let linear = |c: f32| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.212_6 * linear(r) + 0.715_2 * linear(g) + 0.072_2 * linear(b)
}

/// The light color that separates the slices and writes on them, and the slices: hues turned
/// from the primary one, neighbours far apart, all dark enough under that light color.
fn pie_colors(colors: &Colors, dark: bool) -> (Hsla, [Hsla; PIE_HUES as usize]) {
    let paper = if dark {
        colors.on_surface
    } else {
        colors.surface
    };
    let target = (luminance(paper) + 0.05) / PIE_CONTRAST - 0.05;
    let slices = std::array::from_fn(|slice| {
        let turns = u8::try_from(slice).unwrap_or_default().wrapping_mul(3) % PIE_HUES;
        let mut color = colors.primary;
        color.h = (color.h + f32::from(turns) / f32::from(PIE_HUES)).fract();
        color.s = color.s.max(0.45);
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..16 {
            color.l = f32::midpoint(low, high);
            if luminance(color) > target {
                high = color.l;
            } else {
                low = color.l;
            }
        }
        color.l = low;
        color
    });
    (paper, slices)
}

fn pie_variables(colors: &Colors, dark: bool) -> String {
    let (paper, slices) = pie_colors(colors, dark);
    let paper = hex(paper);
    let fills: String = (1..=12_usize)
        .zip(slices.iter().cycle())
        .map(|(number, slice)| format!(r#","pie{number}":"{}""#, hex(*slice)))
        .collect();
    format!(
        r#","pieOpacity":"1","pieStrokeColor":"{paper}","pieStrokeWidth":"2px","pieOuterStrokeColor":"{paper}","pieOuterStrokeWidth":"2px","pieSectionTextColor":"{paper}"{fills}"#
    )
}

/// The percentage under which a slice is too thin to hold it.
const THIN_SLICE: f32 = 3.0;

/// A pie source whose thin slices give their percentage in the legend, and what to take out of
/// its SVG so that they do not give it on the slice too.
fn thin_slices(source: &str) -> (String, Vec<String>) {
    let slice = |line: &str| {
        let (label, value) = line.rsplit_once(':')?;
        let label = label.trim_end().strip_suffix('"')?;
        label.trim_start().starts_with('"').then_some(())?;
        Some((label.to_owned(), value.trim().parse::<f32>().ok()?))
    };
    let total: f32 = source
        .lines()
        .filter_map(slice)
        .map(|(_, value)| value)
        .sum();
    let mut hidden = Vec::new();
    let named: Vec<String> = source
        .lines()
        .map(|line| {
            let Some((label, value)) = slice(line) else {
                return line.to_owned();
            };
            let percent = format!("{:.0}", value / total * 100.0);
            if percent.parse().is_ok_and(|p: f32| p >= THIN_SLICE) {
                return line.to_owned();
            }
            hidden.push(format!(">{percent}%</text>"));
            format!("{label} ({percent}%)\" : {value}")
        })
        .collect();
    (named.join("\n"), hidden)
}

/// The `init` directive that gives Mermaid's `base` theme the colors of the app.
fn theme(colors: &Colors, dark: bool) -> String {
    let [surface, text, soft, line] = [
        colors.surface,
        colors.on_surface,
        colors.surface_container_high,
        colors.on_surface_variant,
    ]
    .map(hex);
    let family = fonts().1;
    let fills = [
        colors.primary_container,
        colors.secondary_container,
        colors.tertiary_container,
    ]
    .map(hex);
    let inks = [
        colors.on_primary_container,
        colors.on_secondary_container,
        colors.on_tertiary_container,
    ]
    .map(hex);
    let strokes = [colors.primary, colors.secondary, colors.tertiary].map(hex);
    let [primary, secondary, tertiary] = &fills;
    let [ink, second_ink, third_ink] = &inks;
    let border = &strokes[0];

    let mut variables = format!(
        r#""darkMode":{dark},"fontFamily":"{family}","background":"{surface}","primaryColor":"{primary}","primaryTextColor":"{ink}","primaryBorderColor":"{border}","secondaryColor":"{secondary}","secondaryTextColor":"{second_ink}","tertiaryColor":"{soft}","tertiaryTextColor":"{text}","mainBkg":"{primary}","lineColor":"{line}","textColor":"{text}","titleColor":"{text}","noteBkgColor":"{tertiary}","noteTextColor":"{third_ink}""#
    );
    // The names of git branches, on the branch color.
    let on_strokes = [colors.on_primary, colors.on_secondary, colors.on_tertiary].map(hex);
    // The series of timelines and git graphs.
    for series in 0..12_usize {
        let at = series.checked_rem(3).unwrap_or_default();
        let (fill, on) = (&fills[at], &inks[at]);
        variables.push_str(&format!(
            r#","cScale{series}":"{fill}","cScaleLabel{series}":"{on}","git{series}":"{}""#,
            strokes[at]
        ));
        variables.push_str(&format!(
            r#","gitBranchLabel{series}":"{}""#,
            on_strokes[at]
        ));
    }
    variables.push_str(&pie_variables(colors, dark));
    // A legend beside a pie is wider than a phone.
    format!(
        r#"%%{{init: {{"theme":"base","pie":{{"legendPosition":"bottom"}},"themeVariables":{{{variables}}}}}}}%%"#
    )
}

/// The diagram `source`, at `zoom` times its natural size on a screen of `scale` device pixels
/// per logical pixel.
pub(crate) fn request(
    source: &str,
    colors: &Colors,
    dark: bool,
    zoom: f32,
    scale: f32,
    cx: &mut App,
) -> State {
    if !is_drawn(source) {
        return State::Failed;
    }
    let themed = themed(source, &theme(colors, dark));
    let key = format!("mermaid {zoom} {scale} {themed}");
    drawing::request(key, move || render(&themed, zoom, scale), cx)
}

/// `source` with the directive, after its front matter if it has one.
fn themed(source: &str, directive: &str) -> String {
    let at = front_matter(source);
    let (head, body) = source.split_at_checked(at).unwrap_or(("", source));
    format!("{head}{directive}\n{body}")
}

fn svg(source: &str) -> Option<String> {
    let body = source.lines().map(str::trim);
    let is_pie = body
        .filter(|line| !line.starts_with("%%"))
        .any(|line| line.split_whitespace().next() == Some("pie"));
    if !is_pie {
        return engine_svg(source);
    }
    let (named, hidden) = thin_slices(source);
    let svg = engine_svg(&named)?;
    Some(
        hidden
            .iter()
            .fold(svg, |svg, label| svg.replace(label, "></text>")),
    )
}

fn engine_svg(source: &str) -> Option<String> {
    let request = SvgRequest {
        environment: SvgEnvironment::deterministic()
            .with_resource_policy(RenderResourcePolicy::interactive()),
        pipeline: Some(SvgPipeline::resvg_safe()),
        ..SvgRequest::default()
    };
    let control = OperationControl::new().with_deadline(DEADLINE);
    match Renderer::new().render(RenderRequest::svg(source, control, request)) {
        Ok(RenderOutput::Svg(Some(svg))) => Some(svg.into_parts().0),
        Ok(_) => None,
        Err(error) => {
            log::debug!("diagram not drawn: {error}");
            None
        }
    }
}

/// The first of these that the system has draws the text, Android's first.
const FAMILIES: [&str; 6] = [
    "Roboto",
    "Noto Sans",
    "Helvetica",
    "DejaVu Sans",
    "Liberation Sans",
    "Arial",
];

/// The fonts of the system, read once, and the family used.
fn fonts() -> (Arc<usvg::fontdb::Database>, &'static str) {
    static FONTS: OnceLock<(Arc<usvg::fontdb::Database>, &str)> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            let mut fonts = usvg::fontdb::Database::new();
            fonts.load_system_fonts();
            // fontdb does not know where Android keeps them.
            fonts.load_fonts_dir("/system/fonts");
            let has = |name: &str| {
                fonts
                    .faces()
                    .any(|face| face.families.iter().any(|(family, _)| family == name))
            };
            let family = FAMILIES.into_iter().find(|name| has(name));
            let family = family.unwrap_or(FAMILIES[0]);
            fonts.set_sans_serif_family(family);
            fonts.set_serif_family(family);
            (Arc::new(fonts), family)
        })
        .clone()
}

fn parse(svg: &str) -> Option<usvg::Tree> {
    let (fontdb, family) = fonts();
    let options = usvg::Options {
        fontdb,
        font_family: family.into(),
        // A diagram comes from untrusted text: it may read no file and fetch nothing.
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    usvg::Tree::from_str(svg, &options).ok()
}

/// `None` when it cannot be drawn, or would be too large.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "sizes checked against the bounds"
)]
fn render(source: &str, zoom: f32, scale: f32) -> Option<Raster> {
    let tree = parse(&svg(source)?)?;
    let size = tree.size();
    let (wide, high) = (size.width() * zoom * scale, size.height() * zoom * scale);
    #[expect(clippy::cast_precision_loss, reason = "small constants")]
    let (side, area) = (MAX_SIDE as f32, MOST_PIXELS as f32);
    let sharpness = (side / wide)
        .min(side / high)
        .min((area / (wide * high)).sqrt())
        .min(1.0);
    if !sharpness.is_finite() || sharpness < LEAST_SHARPNESS {
        return None;
    }
    let pixels = |length: f32| ((length * sharpness).floor() as u32).max(1);
    let mut pixmap = tiny_skia::Pixmap::new(pixels(wide), pixels(high))?;
    let painted = zoom * scale * sharpness;
    let transform = tiny_skia::Transform::from_scale(painted, painted);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let (columns, rows) = (pixmap.width(), pixmap.height());
    let straight: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    let scale = scale * sharpness;
    Some(Raster {
        pixels: image::RgbaImage::from_raw(columns, rows, straight)?,
        scale,
        margin: 0.0,
        ascent: rows as f32 / scale,
    })
}

#[cfg(test)]
mod tests;
