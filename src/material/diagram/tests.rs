#![allow(clippy::unwrap_used, reason = "tests")]

use super::{KINDS, is_drawn, render, theme, themed};
use crate::theme::Theme;

fn drawn(source: &str) -> Option<(u32, u32)> {
    let themed = themed(source, &theme(&Theme::default().light, false));
    render(&themed, 1.0, 2.0).map(|raster| raster.pixels.dimensions())
}

const SAMPLES: [&str; 13] = [
    "flowchart TD\n a[Début] --> b{Choix ?} -->|oui| c",
    "graph LR\n a-->b",
    "sequenceDiagram\n A->>B: salut\n B-->>A: bonjour",
    "classDiagram\n Animal <|-- Duck",
    "stateDiagram\n [*] --> Still",
    "stateDiagram-v2\n [*] --> Still",
    "erDiagram\n A ||--o{ B : has",
    "journey\n title J\n section S\n  Réveil: 3: Moi",
    "gantt\n dateFormat YYYY-MM-DD\n section S\n t :a, 2026-01-01, 3d",
    "pie\n \"a\" : 3\n \"b\" : 1",
    "timeline\n 1789 : Révolution",
    "quadrantChart\n x-axis a --> b\n y-axis c --> d\n p: [0.3, 0.6]",
    "gitGraph\n commit\n branch dev\n commit",
];

#[test]
fn each_listed_kind_is_drawn() {
    for (kind, sample) in KINDS.iter().zip(SAMPLES) {
        assert!(sample.starts_with(kind) && is_drawn(sample), "{kind}");
        assert!(drawn(sample).is_some(), "{kind}");
    }
}

#[test]
fn other_kinds_and_front_matter_are_told_apart() {
    assert!(!is_drawn("mindmap\n  root"));
    assert!(!is_drawn("not a diagram"));
    let titled = "---\ntitle: T\n---\nflowchart TD\n a-->b";
    assert!(is_drawn(titled));
    assert!(drawn(titled).is_some());
}

#[test]
fn hostile_sources_end_in_time_and_draw_nothing_huge() {
    let nested: String = (0..300).map(|i| format!("subgraph s{i}\n")).collect();
    let cases = [
        format!("flowchart TD\n{nested}a-->b\n{}", "end\n".repeat(300)),
        format!("flowchart TD\n a[\"{}\"]", "x".repeat(7_000)),
        format!("sequenceDiagram\n{}", " A->>B: x\n".repeat(600)),
        (0..40)
            .flat_map(|i| (0..20).map(move |j| format!(" a{i}-->a{j}\n")))
            .fold(String::from("flowchart TD\n"), |all, edge| all + &edge),
        "flowchart TD\n a[\"<img src='/etc/passwd'/>\"] --> b\n click a href \"javascript:alert(1)\""
            .into(),
        "flowchart TD\n a --> --> \n((( ".into(),
    ];
    for source in cases {
        let started = std::time::Instant::now();
        let owned = source.clone();
        let size = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || drawn(&owned))
            .unwrap()
            .join()
            .unwrap();
        // The test build is not optimised.
        assert!(started.elapsed().as_secs() < 20, "{}", &source[..40]);
        assert!(size.is_none_or(|(w, h)| w <= 4096 && h <= 4096));
    }
}
