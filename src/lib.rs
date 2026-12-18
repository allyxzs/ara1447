//! ARA 1447 — Solar System Scale Model core.
//! True-scale model: choose the Sun's model diameter, get every planet's
//! model size and walking distance. Mean diameters / semi-major axes.

pub const VERSION: &str = "1.0.0";
pub const PORT: u16 = 14470;
pub const REFERENCE_DATE: &str = "2026-12-18";
pub const AU_KM: f64 = 149_597_870.7;
pub const SUN_DIAMETER_KM: f64 = 1_392_700.0;

pub struct Body {
    pub name: &'static str,
    pub diameter_km: f64,
    pub distance_au: f64,
    pub color: &'static str,
}

pub const BODIES: &[Body] = &[
    Body { name: "Mercury", diameter_km: 4_879.0, distance_au: 0.387, color: "#a8a29e" },
    Body { name: "Venus", diameter_km: 12_104.0, distance_au: 0.723, color: "#f59e0b" },
    Body { name: "Earth", diameter_km: 12_742.0, distance_au: 1.000, color: "#38bdf8" },
    Body { name: "Mars", diameter_km: 6_779.0, distance_au: 1.524, color: "#f87171" },
    Body { name: "Jupiter", diameter_km: 139_820.0, distance_au: 5.203, color: "#fdba74" },
    Body { name: "Saturn", diameter_km: 116_460.0, distance_au: 9.537, color: "#fde68a" },
    Body { name: "Uranus", diameter_km: 50_724.0, distance_au: 19.19, color: "#67e8f9" },
    Body { name: "Neptune", diameter_km: 49_244.0, distance_au: 30.07, color: "#818cf8" },
];

#[derive(Debug, Clone)]
pub struct ModelRow {
    pub name: &'static str,
    pub color: &'static str,
    pub diameter_km: f64,
    pub distance_au: f64,
    pub model_diameter_cm: f64,
    pub model_distance_m: f64,
    pub walk_from_previous_m: f64,
}

#[derive(Debug, Clone)]
pub struct Model {
    pub sun_diameter_cm: f64,
    pub scale_denominator: f64,
    pub rows: Vec<ModelRow>,
    pub total_walk_m: f64,
    pub field_m: Option<f64>,
    pub fits_field: Option<bool>,
}

pub fn build_model(sun_diameter_cm: f64, field_m: Option<f64>) -> Result<Model, String> {
    if !(sun_diameter_cm > 0.0) || sun_diameter_cm > 100_000.0 {
        return Err("sun_diameter_cm must be between 0 and 100000".into());
    }
    if let Some(f) = field_m {
        if !(f > 0.0) {
            return Err("field_m must be positive".into());
        }
    }
    let sun_model_m = sun_diameter_cm / 100.0;
    let scale = SUN_DIAMETER_KM * 1000.0 / sun_model_m; // 1 : scale
    let mut rows = Vec::new();
    let mut prev_m = 0.0;
    for b in BODIES {
        let dist_m = b.distance_au * AU_KM * 1000.0 / scale;
        rows.push(ModelRow {
            name: b.name,
            color: b.color,
            diameter_km: b.diameter_km,
            distance_au: b.distance_au,
            model_diameter_cm: b.diameter_km * 1000.0 / scale * 100.0,
            model_distance_m: dist_m,
            walk_from_previous_m: dist_m - prev_m,
        });
        prev_m = dist_m;
    }
    let total = rows.last().map(|r| r.model_distance_m).unwrap_or(0.0);
    Ok(Model {
        sun_diameter_cm,
        scale_denominator: scale,
        rows,
        total_walk_m: total,
        field_m,
        fits_field: field_m.map(|f| total <= f),
    })
}

pub fn demo_model() -> Model {
    build_model(100.0, Some(4000.0)).expect("demo model")
}

fn num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{:.4}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn model_json(m: &Model) -> String {
    let rows: Vec<String> = m.rows.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"color\":\"{}\",\"diameter_km\":{},\"distance_au\":{},\"model_diameter_cm\":{},\"model_distance_m\":{},\"walk_from_previous_m\":{}}}",
        r.name, r.color, num(r.diameter_km), num(r.distance_au),
        num(r.model_diameter_cm), num(r.model_distance_m), num(r.walk_from_previous_m)
    )).collect();
    format!(
        "{{\"reference_date\":\"{}\",\"sun_diameter_cm\":{},\"scale_denominator\":{},\"total_walk_m\":{},\"field_m\":{},\"fits_field\":{},\"planets\":[{}]}}",
        REFERENCE_DATE, num(m.sun_diameter_cm), num(m.scale_denominator), num(m.total_walk_m),
        m.field_m.map(num).unwrap_or_else(|| "null".into()),
        m.fits_field.map(|b| b.to_string()).unwrap_or_else(|| "null".into()),
        rows.join(",")
    )
}

/// Minimal extractor for numeric fields in a flat JSON object (stdlib only).
pub fn json_number(input: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let start = input.find(&pat)? + pat.len();
    let rest = input[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

pub fn chart_svg() -> String {
    let m = demo_model();
    let (width, height, left, top, plot_w) = (960, 520, 150, 70, 720.0);
    let max_log = (m.total_walk_m + 1.0).log10();
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" font-family=\"sans-serif\">\n"));
    s.push_str(&format!("<rect width=\"{width}\" height=\"{height}\" fill=\"#0b1020\"/>\n"));
    s.push_str("<text x=\"60\" y=\"38\" font-size=\"22\" fill=\"#e2e8f0\">Walking distance from a 100 cm Sun (m, log scale) — ARA 1447</text>\n");
    for (i, r) in m.rows.iter().enumerate() {
        let y = top + i * 50;
        let w = plot_w * (r.model_distance_m + 1.0).log10() / max_log;
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" font-size=\"16\" text-anchor=\"end\" fill=\"#cbd5e1\">{}</text>\n", left - 12, y + 20, r.name));
        s.push_str(&format!("<rect x=\"{left}\" y=\"{y}\" width=\"{w:.1}\" height=\"28\" rx=\"8\" fill=\"{}\"/>\n", r.color));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" font-size=\"15\" fill=\"#e2e8f0\">{:.1} m</text>\n", left as f64 + w + 10.0, y + 20, r.model_distance_m));
    }
    s.push_str(&format!("<text x=\"60\" y=\"{}\" font-size=\"13\" fill=\"#64748b\">True scale 1 : {:.3e} · reference {} · generated by ARA 1447</text></svg>\n",
        height - 18, m.scale_denominator, REFERENCE_DATE));
    s
}

pub fn page() -> &'static str {
    include_str!("page.html")
}
