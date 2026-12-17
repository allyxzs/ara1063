use crate::nucleo::{assess, Corridor};

/// Risk-score bars per corridor (0-100), deterministic byte-for-byte.
pub fn chart_svg(corridors: &[Corridor]) -> String {
    let s = assess(corridors).expect("demo corridors are valid");
    let colors = |lvl: &str| match lvl {
        "critical" => "#ff6b6b",
        "high" => "#ff8f5a",
        "moderate" => "#ffc65c",
        _ => "#3ddc97",
    };
    let height = 110 + s.ranking.len() * 62;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Urban mobility risk by corridor\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#160a0d\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#ffe9e9\">ARA 1063 — Mobility risk by corridor (0-100)</text>\n",
        height
    ));
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 76 + i * 62;
        let w = a.score / 100.0 * 440.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#ffb3b3\">{} ({})</text>",
            y + 22,
            crate::json::escape(&a.name),
            crate::json::escape(&a.mode)
        ));
        out.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"9\" fill=\"{}\"/>",
            y,
            w,
            colors(a.level)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {}</text>\n",
            312.0 + w,
            y + 22,
            a.score,
            a.level
        ));
    }
    out.push_str("</svg>\n");
    out
}
