use crate::astro::{chart_to_varga_signs, format_dms, sign_name, ChartData, Planet};
use crate::config::{AppConfig, ChartStyle};
use crate::i18n;
use crate::photo::{base64_encode, AstroPhoto};
use crate::vedic::{dasha, strength, yogas};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn rgb_hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn svg_kundali(chart: &ChartData, cfg: &AppConfig, lagna_sign: usize, p_signs: [usize; 9], title: &str) -> String {
    let th = &cfg.theme;
    let bg = rgb_hex(th.kun_back);
    let ln = rgb_hex(th.kun_line);
    let bd = rgb_hex(th.kun_border);
    let tx = rgb_hex(th.kun_text);
    let nm = rgb_hex(th.kun_num);
    let size = 320.0;
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<div class="chart-card"><h4>{title}</h4><svg viewBox="0 0 {size} {size}" width="320" height="320" xmlns="http://www.w3.org/2000/svg">"#
    );
    let _ = writeln!(
        s,
        r#"<rect x="4" y="4" width="312" height="312" fill="{bg}" stroke="{bd}" stroke-width="{}"/>"#,
        th.kun_border_width
    );

    let mut house_planets: Vec<Vec<String>> = vec![Vec::new(); 12];
    house_planets[0].push(i18n::asc_short(cfg.language).to_string());
    for (i, &ps) in p_signs.iter().enumerate() {
        let p = Planet::from_index(i);
        let h = (ps + 12 - lagna_sign) % 12;
        let mut lbl = p.short(cfg.language).to_string();
        if chart.planets[i].retrograde && !matches!(p, Planet::Rahu | Planet::Ketu) {
            lbl.push('R');
        }
        house_planets[h].push(lbl);
    }

    match cfg.chart_style {
        ChartStyle::NorthIndian => {
            let lw = th.kun_line_width;
            let _ = writeln!(s, r#"<line x1="4" y1="4" x2="316" y2="316" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="316" y1="4" x2="4" y2="316" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<polygon points="160,4 316,160 160,316 4,160" fill="none" stroke="{ln}" stroke-width="{lw}"/>"#);
            let centers: [(f32, f32); 12] = [
                (160.0, 82.0), (82.0, 42.0), (42.0, 82.0), (82.0, 160.0),
                (42.0, 238.0), (82.0, 278.0), (160.0, 238.0), (238.0, 278.0),
                (278.0, 238.0), (238.0, 160.0), (278.0, 82.0), (238.0, 42.0),
            ];
            for h in 0..12 {
                let (cx, cy) = centers[h];
                let snum = ((lagna_sign + h) % 12) + 1;
                let _ = writeln!(
                    s,
                    r#"<text x="{cx}" y="{}" text-anchor="middle" font-size="11" fill="{nm}" font-weight="bold">{snum}</text>"#,
                    cy - 14.0
                );
                let txt = house_planets[h].join(" ");
                let _ = writeln!(
                    s,
                    r#"<text x="{cx}" y="{}" text-anchor="middle" font-size="12" fill="{tx}">{txt}</text>"#,
                    cy + 6.0
                );
            }
        }
        ChartStyle::EastIndian => {
            let lw = th.kun_line_width;
            let _ = writeln!(s, r#"<line x1="108" y1="4" x2="108" y2="316" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="212" y1="4" x2="212" y2="316" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="4" y1="108" x2="316" y2="108" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="4" y1="212" x2="316" y2="212" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="4" y1="4" x2="108" y2="108" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="316" y1="4" x2="212" y2="108" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="4" y1="316" x2="108" y2="212" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<line x1="316" y1="316" x2="212" y2="212" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<text x="160" y="164" text-anchor="middle" font-size="13" fill="{nm}" font-weight="bold">{title}</text>"#);
            let mut sp: Vec<Vec<String>> = vec![Vec::new(); 12];
            sp[lagna_sign].push(i18n::asc_short(cfg.language).into());
            for (i, &ps) in p_signs.iter().enumerate() {
                let p = Planet::from_index(i);
                let mut lbl = p.short(cfg.language).to_string();
                if chart.planets[i].retrograde && !matches!(p, Planet::Rahu | Planet::Ketu) {
                    lbl.push('R');
                }
                sp[ps].push(lbl);
            }
            let rc: [(f32, f32); 12] = [
                (160.0, 56.0), (74.0, 34.0), (34.0, 74.0), (56.0, 160.0),
                (34.0, 246.0), (74.0, 286.0), (160.0, 264.0), (246.0, 286.0),
                (286.0, 246.0), (264.0, 160.0), (286.0, 74.0), (246.0, 34.0),
            ];
            for sign in 0..12 {
                let (cx, cy) = rc[sign];
                let _ = writeln!(s, r#"<text x="{cx}" y="{}" text-anchor="middle" font-size="10" fill="{nm}" font-weight="bold">{}</text>"#, cy - 8.0, i18n::sign_short(sign, cfg.language));
                let _ = writeln!(s, r#"<text x="{cx}" y="{}" text-anchor="middle" font-size="11" fill="{tx}">{}</text>"#, cy + 8.0, sp[sign].join(" "));
            }
        }
        ChartStyle::SouthIndian => {
            let lw = th.kun_line_width;
            for k in 1..4 {
                let pos = 4.0 + k as f32 * 78.0;
                let _ = writeln!(s, r#"<line x1="{pos}" y1="4" x2="{pos}" y2="316" stroke="{ln}" stroke-width="{lw}"/>"#);
                let _ = writeln!(s, r#"<line x1="4" y1="{pos}" x2="316" y2="{pos}" stroke="{ln}" stroke-width="{lw}"/>"#);
            }
            let _ = writeln!(s, r#"<rect x="82" y="82" width="156" height="156" fill="{bg}" stroke="{ln}" stroke-width="{lw}"/>"#);
            let _ = writeln!(s, r#"<text x="160" y="164" text-anchor="middle" font-size="13" fill="{nm}" font-weight="bold">{title}</text>"#);
            const CELLS: [(usize, usize); 12] = [
                (1, 0), (2, 0), (3, 0), (3, 1),
                (3, 2), (3, 3), (2, 3), (1, 3),
                (0, 3), (0, 2), (0, 1), (0, 0),
            ];
            let mut sign_planets: Vec<Vec<String>> = vec![Vec::new(); 12];
            sign_planets[lagna_sign].push(i18n::asc_short(cfg.language).into());
            for (i, &ps) in p_signs.iter().enumerate() {
                let p = Planet::from_index(i);
                sign_planets[ps].push(p.short(cfg.language).to_string());
            }
            for sign in 0..12 {
                let (gx, gy) = CELLS[sign];
                let x = 4.0 + gx as f32 * 78.0;
                let y = 4.0 + gy as f32 * 78.0;
                let _ = writeln!(s, r#"<text x="{}" y="{}" font-size="10" fill="{nm}">{}</text>"#, x + 5.0, y + 14.0, i18n::sign_short(sign, cfg.language));
                let _ = writeln!(s, r#"<text x="{}" y="{}" font-size="12" fill="{tx}">{}</text>"#, x + 6.0, y + 40.0, sign_planets[sign].join(" "));
            }
        }
    }
    let _ = writeln!(s, "</svg></div>");
    s
}

pub fn generate_html_report(chart: &ChartData, cfg: &AppConfig) -> String {
    let th = &cfg.theme;
    let heading = rgb_hex(th.heading_col);
    let subhead = rgb_hex(th.sub_head_col);
    let norm = rgb_hex(th.norm_text_col);
    let tback = rgb_hex(th.table_back_col);
    let thead = rgb_hex(th.table_head_col);
    let thtxt = rgb_hex(th.table_head_text_col);
    let per_col = rgb_hex(th.per_name_col);
    let comp_col = rgb_hex(th.company_name_col);
    let addr_col = rgb_hex(th.company_address_col);
    let line_col = rgb_hex(th.top_line_col);

    let photo_uri: Option<String> = {
        let p = cfg.report.astrologer_photo_path.trim();
        if !p.is_empty() && Path::new(p).exists() {
            AstroPhoto::load_square(Path::new(p), 160)
                .ok()
                .and_then(|ap| ap.to_png_bytes())
                .map(|png| format!("data:image/png;base64,{}", base64_encode(&png)))
        } else {
            None
        }
    };

    let mut html = String::new();
    let _ = write!(
        html,
        r#"<!DOCTYPE html><html><head><meta charset="utf-8"><title>{}</title>
<style>
body {{ font-family: "Noto Sans", "Noto Sans Devanagari", "Noto Sans Bengali", sans-serif; margin: 28px; color: {norm}; background: #fff; line-height: 1.45; }}
h1, h2 {{ font-family: "Noto Serif", "Noto Sans Devanagari", "Noto Sans Bengali", Georgia, serif; color: {heading}; border-bottom: 2px solid {line_col}; padding-bottom: 4px; }}
h3 {{ color: {subhead}; }}
.cover {{ border: 3px double {line_col}; padding: 26px; text-align: center; margin-bottom: 24px; background: {tback}; }}
.pname {{ font-family: "Noto Serif", "Noto Sans Devanagari", "Noto Sans Bengali", Georgia, serif; color: {per_col}; font-size: 26px; font-weight: bold; margin: 8px 0; }}
.astro-card {{ display: inline-flex; align-items: center; gap: 14px; margin-top: 14px; padding: 10px 18px; border: 1.5px solid {line_col}; border-radius: 8px; background: #fffdf5; text-align: left; }}
.astro-photo {{ width: 72px; height: 72px; border-radius: 50%; object-fit: cover; border: 2.5px solid {line_col}; }}
.comp {{ font-family: "Noto Serif", "Noto Sans Devanagari", "Noto Sans Bengali", Georgia, serif; color: {comp_col}; font-weight: bold; font-size: 16px; margin: 0; }}
.role {{ color: {subhead}; font-weight: 600; font-size: 13px; margin: 2px 0; }}
.addr {{ color: {addr_col}; font-size: 12px; margin: 2px 0; }}
.charts {{ display: flex; flex-wrap: wrap; gap: 18px; justify-content: center; margin: 16px 0; }}
.chart-card {{ text-align: center; }}
table {{ border-collapse: collapse; width: 100%; margin: 12px 0; font-size: 13px; background: {tback}; }}
th, td {{ border: 1px solid #b89a6a; padding: 6px 8px; text-align: left; }}
th {{ background: {thead}; color: {thtxt}; }}
.wm {{ position: fixed; top: 45%; left: 50%; transform: translate(-50%, -50%) rotate(-30deg); font-size: 26px; font-weight: bold; color: rgba(180, 96, 20, 0.13); pointer-events: none; white-space: nowrap; z-index: 0; }}
.wm-photo {{ position: fixed; bottom: 28px; right: 28px; width: 110px; height: 110px; border-radius: 50%; opacity: 0.14; pointer-events: none; z-index: 0; object-fit: cover; }}
.wm-footer {{ margin-top: 24px; border-top: 2px solid {line_col}; padding-top: 8px; text-align: center; font-size: 12px; color: {addr_col}; }}
@media print {{ body {{ margin: 10mm; }} }}
</style></head><body>"#,
        cfg.report.report_title
    );

    if cfg.report.watermark_enabled {
        let wm = cfg.report.watermark_line();
        if !wm.is_empty() {
            let _ = writeln!(html, r#"<div class="wm">{wm}</div>"#);
        }
        if cfg.report.photo_in_watermark {
            if let Some(ref uri) = photo_uri {
                let _ = writeln!(html, r#"<img class="wm-photo" src="{uri}" alt="">"#);
            }
        }
    }

    if cfg.report.include_cover {
        let photo_html = if let Some(ref uri) = photo_uri {
            format!(r#"<img class="astro-photo" src="{uri}" alt="Astrologer">"#)
        } else {
            String::new()
        };
        let role_html = if !cfg.report.astrologer_title.trim().is_empty() {
            format!(r#"<div class="role">{}</div>"#, cfg.report.astrologer_title.trim())
        } else {
            String::new()
        };
        let mut contact = Vec::new();
        if !cfg.report.display_phone.trim().is_empty() {
            contact.push(format!("Ph: {}", cfg.report.display_phone.trim()));
        }
        if !cfg.report.astrologer_email.trim().is_empty() {
            contact.push(cfg.report.astrologer_email.trim().to_string());
        }
        if !cfg.report.display_address.trim().is_empty() {
            contact.push(cfg.report.display_address.trim().to_string());
        }
        let _ = writeln!(
            html,
            r#"<div class="cover"><h1>{}</h1><div class="pname">{}</div>
<p>{:04}-{:02}-{:02} {:02}:{:02}:{:02} (TZ {:+.2}h) | {}, {} ({:.4}, {:.4})</p>
<p>{} ({}) | {}</p>
<div class="astro-card">{photo_html}<div><div class="comp">{}</div>{role_html}<div class="addr">{}</div></div></div></div>"#,
            cfg.report.report_title,
            chart.profile.name,
            chart.profile.year, chart.profile.month, chart.profile.day,
            chart.profile.hour, chart.profile.minute, chart.profile.second,
            chart.profile.tz_offset_hours,
            chart.profile.place, chart.profile.country, chart.profile.latitude, chart.profile.longitude,
            chart.ayanamsha_mode.label(),
            format_dms(chart.ayanamsha),
            chart.house_system.label(),
            cfg.report.display_name,
            contact.join(" | "),
        );
    }

    let (d1_l, d1_p) = chart_to_varga_signs(chart, 1);
    let (d9_l, d9_p) = chart_to_varga_signs(chart, 9);
    let _ = writeln!(html, r#"<h2>{}</h2><div class="charts">"#, i18n::tr(cfg.language, "Natal & Navamsa Charts", "लग्न एवं नवांश कुण्डली", "লগ্ন ও নবাংশ কোষ্ঠী"));
    html.push_str(&svg_kundali(chart, cfg, d1_l, d1_p, i18n::tr(cfg.language, "D1 Lagna", "लग्न कुण्डली (D1)", "লগ্ন কোষ্ঠী (D1)")));
    html.push_str(&svg_kundali(chart, cfg, d9_l, d9_p, i18n::tr(cfg.language, "D9 Navamsa", "नवांश कुण्डली (D9)", "নবাংশ কোষ্ঠী (D9)")));
    if cfg.report.include_vargas {
        let (d10_l, d10_p) = chart_to_varga_signs(chart, 10);
        html.push_str(&svg_kundali(chart, cfg, d10_l, d10_p, i18n::tr(cfg.language, "D10 Dasamsa", "दशांश कुण्डली (D10)", "দশাংশ কোষ্ঠী (D10)")));
    }
    let _ = writeln!(html, "</div>");

    let _ = writeln!(html, "<h2>{}</h2><table><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr>",
        i18n::tr(cfg.language, "Planetary Positions", "ग्रह स्थिति", "গ্রহ অবস্থান"),
        i18n::tr(cfg.language, "Planet", "ग्रह", "গ্রহ"),
        i18n::tr(cfg.language, "Sign", "राशि", "রাশি"),
        i18n::tr(cfg.language, "Degree", "अंश", "ডিগ্রি"),
        i18n::tr(cfg.language, "House", "भाव", "ভাব"),
        i18n::tr(cfg.language, "Nakshatra", "नक्षत्र", "নক্ষত্র"),
        i18n::tr(cfg.language, "Dignity", "अवस्था", "অবস্থা"),
    );
    let _ = writeln!(
        html,
        "<tr><td>{}</td><td>{}</td><td>{}</td><td>1</td><td>{} ({})</td><td>-</td></tr>",
        i18n::asc_short(cfg.language),
        sign_name(chart.lagna_sign, cfg.language),
        format_dms(chart.lagna_deg_in_sign),
        i18n::nakshatra_name(chart.lagna_nakshatra_idx, cfg.language),
        chart.lagna_pada
    );
    for pp in &chart.planets {
        let _ = writeln!(
            html,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{} ({})</td><td>{}</td></tr>",
            pp.planet.name(cfg.language),
            sign_name(pp.sign, cfg.language),
            format_dms(pp.deg_in_sign),
            pp.house,
            i18n::nakshatra_name(pp.nakshatra_idx, cfg.language),
            pp.pada,
            i18n::dignity_label(pp.dignity, cfg.language)
        );
    }
    let _ = writeln!(html, "</table>");

    if cfg.report.include_predictions {
        let _ = writeln!(
            html,
            "<h2>{}</h2><p>{}</p>",
            i18n::tr(cfg.language, "General Predictions", "सामान्य फलादेश", "সাধারণ ফলাফল"),
            i18n::general_prediction_for_lagna(chart.lagna_sign, cfg.language)
        );
    }

    if cfg.report.include_dasha {
        let _ = writeln!(html, "<h2>{}</h2><table><tr><th>{}</th><th>Start</th><th>End</th><th>Years</th></tr>",
            i18n::tr(cfg.language, "Vimshottari Mahadasha", "विंशोत्तरी महादशा", "বিংশোত্তরী মহাদশা"),
            i18n::tr(cfg.language, "Lord", "स्वामी", "অধিপতি")
        );
        for m in dasha::vimshottari_dashas(chart, 1.0) {
            let _ = writeln!(html, "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.2}</td></tr>", m.lord.name(cfg.language), m.start, m.end, m.years);
        }
        let _ = writeln!(html, "</table>");
    }

    if cfg.report.include_ashtakavarga {
        let av = strength::compute_ashtakavarga(chart);
        let _ = writeln!(html, "<h2>Sarvashtakavarga</h2><table><tr>");
        for s in 0..12 { let _ = write!(html, "<th>{}</th>", i18n::sign_short(s, cfg.language)); }
        let _ = writeln!(html, "</tr><tr>");
        for s in 0..12 { let _ = write!(html, "<td><strong>{}</strong></td>", av.sarva[s]); }
        let _ = writeln!(html, "</tr></table>");
    }

    if cfg.report.include_yogas {
        let _ = writeln!(html, "<h2>Yogas</h2><ul>");
        for y in yogas::detect_yogas(chart) {
            let _ = writeln!(html, "<li><strong>{}</strong> [{}]: {}</li>", y.name, y.strength, y.description);
        }
        let _ = writeln!(html, "</ul>");
    }

    html.push_str("</body></html>");
    html
}

pub fn generate_text_report(chart: &ChartData, cfg: &AppConfig) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "=== {} ===", cfg.report.report_title);
    let _ = writeln!(s, "{} ({})", cfg.report.display_name, cfg.report.display_address);
    let _ = writeln!(s, "Native: {}", chart.profile.name);
    let _ = writeln!(
        s,
        "Birth:  {:04}-{:02}-{:02} {:02}:{:02}:{:02} (TZ {:+.2}h)  {}, {}",
        chart.profile.year, chart.profile.month, chart.profile.day,
        chart.profile.hour, chart.profile.minute, chart.profile.second,
        chart.profile.tz_offset_hours, chart.profile.place, chart.profile.country
    );
    let _ = writeln!(s, "Lagna: {} {}", sign_name(chart.lagna_sign, cfg.language), format_dms(chart.lagna_deg_in_sign));
    for pp in &chart.planets {
        let _ = writeln!(
            s,
            "{:<10} {:<12} {}  H{:02}  {:<18} P{}  {}",
            pp.planet.name(cfg.language),
            sign_name(pp.sign, cfg.language),
            format_dms(pp.deg_in_sign),
            pp.house,
            i18n::nakshatra_name(pp.nakshatra_idx, cfg.language),
            pp.pada,
            i18n::dignity_label(pp.dignity, cfg.language)
        );
    }
    let _ = writeln!(s, "\n{}", i18n::general_prediction_for_lagna(chart.lagna_sign, cfg.language));
    s
}

pub fn save_export(filename: &str, content: &str) -> Result<PathBuf, String> {
    let dir = crate::config::AppConfig::export_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(filename);
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(path)
}
