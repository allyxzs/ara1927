//! Deterministic SVG: demo blend dimensions.
use crate::nucleo::demo_result;

pub fn grafico_svg() -> String {
    let d = demo_result();
    let get = |k: &str| d.get(k).and_then(|v| v.as_num()).unwrap_or(0.0);
    let rows: [(&str, f64, f64, &str); 4] = [
        ("Score", get("score"), 100.0, "#facc15"),
        ("Sugar g", get("sugarG"), 40.0, "#fb923c"),
        ("Acid index x10", get("acidIndex") * 10.0, 100.0, "#a3e635"),
        ("Fizz share %", get("fizzShare"), 100.0, "#22d3ee"),
    ];
    let (w, row_h) = (880, 48);
    let h = 84 + rows.len() * row_h;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">",
        w, h, w, h
    );
    out.push_str(&format!("<rect width=\"{}\" height=\"{}\" fill=\"#080a10\"/>", w, h));
    out.push_str("<text x=\"24\" y=\"40\" fill=\"#f2f5f9\" font-size=\"22\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 1927 — Demo blend balance</text>");
    for (i, (label, v, max, color)) in rows.iter().enumerate() {
        let y = 68 + i * row_h;
        let bw = (v / max * 520.0).round() as i64;
        out.push_str(&format!("<text x=\"24\" y=\"{}\" fill=\"#dbe7f3\" font-size=\"16\" font-family=\"sans-serif\">{}</text>", y + 20, label));
        out.push_str(&format!("<rect x=\"210\" y=\"{}\" width=\"520\" height=\"24\" rx=\"8\" fill=\"#ffffff18\"/>", y));
        out.push_str(&format!("<rect x=\"210\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"8\" fill=\"{}\"/>", y, bw, color));
        out.push_str(&format!("<text x=\"{}\" y=\"{}\" fill=\"#a9bccd\" font-size=\"15\" font-family=\"sans-serif\">{}</text>", 222 + bw, y + 20, v));
    }
    out.push_str("</svg>\n");
    out
}
