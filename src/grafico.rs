use crate::nucleo::{assess, demo_input};

pub fn chart_svg() -> String {
    let s = assess(&demo_input()).unwrap();
    let h = 120 + s.items.len() * 58;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"ARA 1563 chart\">\n",
        h);
    out += &format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#0b0f16\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#f1f5f9\">ARA 1563 — Trademark Notebook</text>\n",
        h);
    for (i, it) in s.items.iter().enumerate() {
        let y = 76 + i * 58;
        let w = it.pct / 100.0 * 500.0;
        out += &format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#cbd5e1\">{}</text>",
            y + 22, it.label);
        out += &format!(
            "<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"9\" fill=\"#e879f9\"/>",
            y, w
        );
        out += &format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{}</text>\n",
            312.0 + w, y + 22, it.value);
    }
    out += "</svg>\n";
    out
}
