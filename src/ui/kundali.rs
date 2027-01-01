use crate::astro::{sign_name, ChartData, Planet};
use crate::config::{AppConfig, ChartStyle};
use crate::i18n;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use std::f32::consts::TAU;

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Returns true if the Kundali was clicked (used by Page Designer to open Kundli Designer).
pub fn draw_kundali(
    ui: &mut egui::Ui,
    title: &str,
    lagna_sign: usize,
    planet_signs: [usize; 9],
    chart: &ChartData,
    cfg: &AppConfig,
    size: f32,
) -> bool {
    let th = &cfg.theme;
    let bg = c32(th.kun_back);
    let ln = c32(th.kun_line);
    let bd = c32(th.kun_border);
    let tx = c32(th.kun_text);
    let nm = c32(th.kun_num);
    let retro_col = c32(th.kun_retro);
    let hi = c32(th.kun_lagna_highlight);
    let mut clicked = false;

    ui.vertical(|ui| {
        if !title.is_empty() {
            ui.label(
                egui::RichText::new(title)
                    .font(FontId::new(16.2, egui::FontFamily::Name("semibold".into())))
                    .color(c32(th.heading_col)),
            );
        }
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
        clicked = resp.clicked();
        let p = ui.painter_at(rect);
        let pad = 6.0;
        let r = Rect::from_min_max(
            Pos2::new(rect.min.x + pad, rect.min.y + pad),
            Pos2::new(rect.max.x - pad, rect.max.y - pad),
        );
        let w = r.width();
        let h = r.height();

        p.rect_filled(r, 1.0, bg);

        let mut house_items: Vec<Vec<(String, bool)>> = vec![Vec::new(); 12];
        house_items[0].push((i18n::asc_short(cfg.language).to_string(), false));
        for i in 0..9 {
            let pl = Planet::from_index(i);
            let h_idx = (planet_signs[i] + 12 - lagna_sign) % 12;
            let mut label = pl.short(cfg.language).to_string();
            if th.show_degrees && size >= 230.0 {
                let d = chart.planets[i].deg_in_sign.floor() as u32;
                label = format!("{label}{d}°");
            }
            if chart.planets[i].retrograde && !matches!(pl, Planet::Rahu | Planet::Ketu) {
                label.push('R');
            }
            house_items[h_idx].push((label, chart.planets[i].retrograde));
        }

        let line_stroke = Stroke::new(th.kun_line_width, ln);
        let border_stroke = Stroke::new(th.kun_border_width, bd);

        match cfg.chart_style {
            ChartStyle::NorthIndian => {
                let top = Pos2::new(r.center().x, r.min.y);
                let right = Pos2::new(r.max.x, r.center().y);
                let bottom = Pos2::new(r.center().x, r.max.y);
                let left = Pos2::new(r.min.x, r.center().y);
                let mid = r.center();
                let q_tl = Pos2::new(r.min.x + w * 0.25, r.min.y + h * 0.25);
                let q_tr = Pos2::new(r.min.x + w * 0.75, r.min.y + h * 0.25);

                p.add(Shape::convex_polygon(vec![top, q_tr, mid, q_tl], hi, Stroke::NONE));
                p.line_segment([r.left_top(), r.right_bottom()], line_stroke);
                p.line_segment([r.right_top(), r.left_bottom()], line_stroke);
                p.add(Shape::closed_line(vec![top, right, bottom, left], line_stroke));

                let centers: [(f32, f32); 12] = [
                    (0.50, 0.24), (0.25, 0.11), (0.11, 0.25), (0.24, 0.50),
                    (0.11, 0.75), (0.25, 0.89), (0.50, 0.76), (0.75, 0.89),
                    (0.89, 0.75), (0.76, 0.50), (0.89, 0.25), (0.75, 0.11),
                ];
                let num_centers: [(f32, f32); 12] = [
                    (0.50, 0.42), (0.25, 0.21), (0.20, 0.25), (0.41, 0.50),
                    (0.20, 0.75), (0.25, 0.79), (0.50, 0.58), (0.75, 0.79),
                    (0.80, 0.75), (0.59, 0.50), (0.80, 0.25), (0.75, 0.21),
                ];
                let f_num = FontId::new((size * 0.043).clamp(10.8, 16.8), egui::FontFamily::Name("semibold".into()));

                for house in 0..12 {
                    let sign_num = ((lagna_sign + house) % 12) + 1;
                    let np = Pos2::new(r.min.x + w * num_centers[house].0, r.min.y + h * num_centers[house].1);
                    p.text(np, Align2::CENTER_CENTER, format!("{sign_num}"), f_num.clone(), nm);

                    let items = &house_items[house];
                    if items.is_empty() {
                        continue;
                    }
                    let cp = Pos2::new(r.min.x + w * centers[house].0, r.min.y + h * centers[house].1);
                    let is_diamond = matches!(house, 0 | 3 | 6 | 9);
                    let tight = !is_diamond && items.len() >= 4;
                    let f_pl = FontId::proportional(
                        (size * if tight { 0.034 } else { 0.042 }).clamp(9.0, 16.2),
                    );
                    let row_h = (size * if tight { 0.038 } else { 0.050 }).clamp(10.2, 19.0);
                    let cols = if items.len() > 3 && is_diamond { 2 } else { 1 };
                    let rows = (items.len() + cols - 1) / cols;
                    let start_y = cp.y - (rows as f32 - 1.0) * row_h * 0.5;
                    for (idx, (txt, is_r)) in items.iter().enumerate() {
                        let col = idx % cols;
                        let row = idx / cols;
                        let ox = if cols == 2 { (col as f32 - 0.5) * size * 0.145 } else { 0.0 };
                        let pos = Pos2::new(cp.x + ox, start_y + row as f32 * row_h);
                        p.text(pos, Align2::CENTER_CENTER, txt, f_pl.clone(), if *is_r { retro_col } else { tx });
                    }
                }
            }
            ChartStyle::EastIndian => {
                // Authentic East Indian (Bengali / Oriya / Assamese) sign-fixed 3x3 grid chart
                let cw = w / 3.0;
                let ch = h / 3.0;
                let x0 = r.min.x;
                let y0 = r.min.y;
                let x1 = x0 + cw;
                let x2 = x0 + 2.0 * cw;
                let x3 = r.max.x;
                let y1 = y0 + ch;
                let y2 = y0 + 2.0 * ch;
                let y3 = r.max.y;

                // Highlight Lagna sign region before drawing lines
                let lagna_poly = match lagna_sign {
                    0 => vec![Pos2::new(x1, y0), Pos2::new(x2, y0), Pos2::new(x2, y1), Pos2::new(x1, y1)],
                    1 => vec![Pos2::new(x0, y0), Pos2::new(x1, y0), Pos2::new(x1, y1)],
                    2 => vec![Pos2::new(x0, y0), Pos2::new(x1, y1), Pos2::new(x0, y1)],
                    3 => vec![Pos2::new(x0, y1), Pos2::new(x1, y1), Pos2::new(x1, y2), Pos2::new(x0, y2)],
                    4 => vec![Pos2::new(x0, y2), Pos2::new(x1, y2), Pos2::new(x0, y3)],
                    5 => vec![Pos2::new(x1, y2), Pos2::new(x1, y3), Pos2::new(x0, y3)],
                    6 => vec![Pos2::new(x1, y2), Pos2::new(x2, y2), Pos2::new(x2, y3), Pos2::new(x1, y3)],
                    7 => vec![Pos2::new(x2, y2), Pos2::new(x3, y3), Pos2::new(x2, y3)],
                    8 => vec![Pos2::new(x2, y2), Pos2::new(x3, y2), Pos2::new(x3, y3)],
                    9 => vec![Pos2::new(x2, y1), Pos2::new(x3, y1), Pos2::new(x3, y2), Pos2::new(x2, y2)],
                    10 => vec![Pos2::new(x3, y0), Pos2::new(x3, y1), Pos2::new(x2, y1)],
                    _ => vec![Pos2::new(x2, y0), Pos2::new(x3, y0), Pos2::new(x2, y1)],
                };
                p.add(Shape::convex_polygon(lagna_poly, hi, Stroke::NONE));

                // 3x3 grid lines
                p.line_segment([Pos2::new(x1, y0), Pos2::new(x1, y3)], line_stroke);
                p.line_segment([Pos2::new(x2, y0), Pos2::new(x2, y3)], line_stroke);
                p.line_segment([Pos2::new(x0, y1), Pos2::new(x3, y1)], line_stroke);
                p.line_segment([Pos2::new(x0, y2), Pos2::new(x3, y2)], line_stroke);

                // Diagonal splits in 4 corner cells
                p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], line_stroke);
                p.line_segment([Pos2::new(x3, y0), Pos2::new(x2, y1)], line_stroke);
                p.line_segment([Pos2::new(x0, y3), Pos2::new(x1, y2)], line_stroke);
                p.line_segment([Pos2::new(x3, y3), Pos2::new(x2, y2)], line_stroke);

                // Center title box
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    if title.is_empty() { "Kundali" } else { title },
                    FontId::proportional((size * 0.041).clamp(10.2, 14.4)),
                    nm,
                );

                // Planet items grouped by fixed zodiac sign (0=Aries..11=Pisces)
                let mut sign_items: Vec<Vec<(String, bool)>> = vec![Vec::new(); 12];
                sign_items[lagna_sign].push((i18n::asc_short(cfg.language).to_string(), false));
                for i in 0..9 {
                    let pl = Planet::from_index(i);
                    let mut label = pl.short(cfg.language).to_string();
                    if th.show_degrees && size >= 230.0 {
                        label = format!("{label}{}°", chart.planets[i].deg_in_sign.floor() as u32);
                    }
                    if chart.planets[i].retrograde && !matches!(pl, Planet::Rahu | Planet::Ketu) {
                        label.push('R');
                    }
                    sign_items[planet_signs[i]].push((label, chart.planets[i].retrograde));
                }

                // Exact centroids (frac of w, h) for each sign's region & sign label corner
                let region_centers: [(f32, f32); 12] = [
                    (0.50, 0.18), // 0 Aries
                    (0.22, 0.10), // 1 Taurus (top-left upper)
                    (0.10, 0.22), // 2 Gemini (top-left lower)
                    (0.17, 0.50), // 3 Cancer
                    (0.10, 0.78), // 4 Leo (bot-left upper)
                    (0.22, 0.90), // 5 Virgo (bot-left lower)
                    (0.50, 0.82), // 6 Libra
                    (0.78, 0.90), // 7 Scorpio (bot-right lower)
                    (0.90, 0.78), // 8 Sagittarius (bot-right upper)
                    (0.83, 0.50), // 9 Capricorn
                    (0.90, 0.22), // 10 Aquarius (top-right lower)
                    (0.78, 0.10), // 11 Pisces (top-right upper)
                ];
                let num_pos: [(f32, f32); 12] = [
                    (0.37, 0.05), (0.29, 0.05), (0.05, 0.29), (0.05, 0.38),
                    (0.05, 0.71), (0.29, 0.95), (0.37, 0.71), (0.71, 0.95),
                    (0.95, 0.71), (0.71, 0.38), (0.95, 0.29), (0.71, 0.05),
                ];

                let f_sn = FontId::new((size * 0.033).clamp(9.6, 13.2), egui::FontFamily::Name("semibold".into()));
                for sign in 0..12 {
                    let np = Pos2::new(x0 + w * num_pos[sign].0, y0 + h * num_pos[sign].1);
                    p.text(np, Align2::CENTER_CENTER, i18n::sign_short(sign, cfg.language), f_sn.clone(), nm);

                    let items = &sign_items[sign];
                    if items.is_empty() {
                        continue;
                    }
                    let is_sq = matches!(sign, 0 | 3 | 6 | 9);
                    let cp = Pos2::new(x0 + w * region_centers[sign].0, y0 + h * region_centers[sign].1);
                    let f_pl = FontId::proportional(
                        (size * if is_sq { 0.038 } else { 0.032 }).clamp(9.0, 14.4),
                    );
                    let row_h = (size * if is_sq { 0.049 } else { 0.037 }).clamp(10.2, 16.8);
                    let cols = if items.len() > 2 && is_sq { 2 } else { 1 };
                    let rows = (items.len() + cols - 1) / cols;
                    let start_y = cp.y - (rows as f32 - 1.0) * row_h * 0.5;
                    for (idx, (txt, is_r)) in items.iter().enumerate() {
                        let col = idx % cols;
                        let row = idx / cols;
                        let ox = if cols == 2 { (col as f32 - 0.5) * size * 0.14 } else { 0.0 };
                        p.text(
                            Pos2::new(cp.x + ox, start_y + row as f32 * row_h),
                            Align2::CENTER_CENTER,
                            txt,
                            f_pl.clone(),
                            if *is_r { retro_col } else { tx },
                        );
                    }
                }
            }
            ChartStyle::SouthIndian => {
                let cw = w / 4.0;
                let ch = h / 4.0;
                const CELLS: [(usize, usize); 12] = [
                    (1, 0), (2, 0), (3, 0), (3, 1),
                    (3, 2), (3, 3), (2, 3), (1, 3),
                    (0, 3), (0, 2), (0, 1), (0, 0),
                ];

                let (lx, ly) = CELLS[lagna_sign];
                let lrect = Rect::from_min_size(
                    Pos2::new(r.min.x + lx as f32 * cw, r.min.y + ly as f32 * ch),
                    Vec2::new(cw, ch),
                );
                p.rect_filled(lrect, 0.0, hi);

                for k in 1..4 {
                    let x = r.min.x + k as f32 * cw;
                    let y = r.min.y + k as f32 * ch;
                    p.line_segment([Pos2::new(x, r.min.y), Pos2::new(x, r.max.y)], line_stroke);
                    p.line_segment([Pos2::new(r.min.x, y), Pos2::new(r.max.x, y)], line_stroke);
                }

                let center_rect = Rect::from_min_size(
                    Pos2::new(r.min.x + cw, r.min.y + ch),
                    Vec2::new(cw * 2.0, ch * 2.0),
                );
                p.rect_filled(center_rect, 0.0, bg);
                p.rect_stroke(center_rect, 0.0, line_stroke);
                p.text(
                    center_rect.center(),
                    Align2::CENTER_CENTER,
                    if title.is_empty() { "Kundali" } else { title },
                    FontId::proportional((size * 0.056).clamp(13.2, 20.4)),
                    nm,
                );

                let mut sign_items: Vec<Vec<(String, bool)>> = vec![Vec::new(); 12];
                sign_items[lagna_sign].push((i18n::asc_short(cfg.language).to_string(), false));
                for i in 0..9 {
                    let pl = Planet::from_index(i);
                    let mut label = pl.short(cfg.language).to_string();
                    if th.show_degrees && size >= 230.0 {
                        label = format!("{label}{}°", chart.planets[i].deg_in_sign.floor() as u32);
                    }
                    if chart.planets[i].retrograde && !matches!(pl, Planet::Rahu | Planet::Ketu) {
                        label.push('R');
                    }
                    sign_items[planet_signs[i]].push((label, chart.planets[i].retrograde));
                }

                let f_sn = FontId::new((size * 0.036).clamp(10.2, 13.8), egui::FontFamily::Name("semibold".into()));
                let f_pl = FontId::proportional((size * 0.039).clamp(10.2, 15.0));
                for sign in 0..12 {
                    let (gx, gy) = CELLS[sign];
                    let cell = Rect::from_min_size(
                        Pos2::new(r.min.x + gx as f32 * cw, r.min.y + gy as f32 * ch),
                        Vec2::new(cw, ch),
                    );
                    p.text(
                        Pos2::new(cell.min.x + 3.0, cell.min.y + 2.0),
                        Align2::LEFT_TOP,
                        i18n::sign_short(sign, cfg.language),
                        f_sn.clone(),
                        nm,
                    );
                    for (idx, (txt, is_r)) in sign_items[sign].iter().enumerate() {
                        let y = cell.min.y + 18.0 + idx as f32 * 13.0;
                        if y < cell.max.y - 4.0 {
                            p.text(
                                Pos2::new(cell.min.x + 4.0, y),
                                Align2::LEFT_TOP,
                                txt,
                                f_pl.clone(),
                                if *is_r { retro_col } else { tx },
                            );
                        }
                    }
                }
            }
        }
        p.rect_stroke(r, 1.0, border_stroke);
    });
    clicked
}

/// Classic Sudarshan Chakra (3 concentric circular rings: Lagna outer, Moon middle, Sun inner).
pub fn draw_sudarshan_chakra(ui: &mut egui::Ui, chart: &ChartData, cfg: &AppConfig, size: f32) {
    let th = &cfg.theme;
    let bg = c32(th.kun_back);
    let ln = c32(th.kun_line);
    let tx = c32(th.kun_text);
    let nm = c32(th.kun_num);

    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let max_r = size * 0.46;
    let r_outer = max_r;
    let r_mid = max_r * 0.72;
    let r_inner = max_r * 0.44;
    let r_core = max_r * 0.18;

    p.circle_filled(c, r_outer, bg);
    let st = Stroke::new(th.kun_line_width, ln);
    p.circle_stroke(c, r_outer, Stroke::new(th.kun_border_width, c32(th.kun_border)));
    p.circle_stroke(c, r_mid, st);
    p.circle_stroke(c, r_inner, st);
    p.circle_stroke(c, r_core, st);

    for i in 0..12 {
        let ang = -TAU / 4.0 + (i as f32) * (TAU / 12.0);
        let p0 = Pos2::new(c.x + r_core * ang.cos(), c.y + r_core * ang.sin());
        let p1 = Pos2::new(c.x + r_outer * ang.cos(), c.y + r_outer * ang.sin());
        p.line_segment([p0, p1], st);
    }

    let refs = [
        (chart.lagna_sign, (r_outer + r_mid) * 0.5, i18n::asc_short(cfg.language)),
        (chart.planets[Planet::Moon.index()].sign, (r_mid + r_inner) * 0.5, Planet::Moon.short(cfg.language)),
        (chart.planets[Planet::Sun.index()].sign, (r_inner + r_core) * 0.5, Planet::Sun.short(cfg.language)),
    ];

    let f_sm = FontId::proportional((size * 0.029).clamp(9.0, 12.6));
    let f_in = FontId::proportional((size * 0.024).clamp(8.2, 11.0));
    for (ring_idx, (ref_sign, ring_r, _)) in refs.into_iter().enumerate() {
        for h in 0..12 {
            let sign = (ref_sign + h) % 12;
            let ang = -TAU / 4.0 + (h as f32 + 0.5) * (TAU / 12.0);
            let mut tags = Vec::new();
            for i in 0..9 {
                if chart.planets[i].sign == sign {
                    tags.push(Planet::from_index(i).short(cfg.language));
                }
            }
            let pos = Pos2::new(c.x + ring_r * ang.cos(), c.y + ring_r * ang.sin());
            let sign_label = format!("{}", sign + 1);
            let body = if tags.is_empty() {
                sign_label
            } else if ring_idx == 2 {
                format!("{sign_label}\n{}", tags.join("\n"))
            } else {
                format!("{sign_label}\n{}", tags.join(" "))
            };
            p.text(
                pos,
                Align2::CENTER_CENTER,
                body,
                if ring_idx == 2 { f_in.clone() } else { f_sm.clone() },
                if tags.is_empty() { nm } else { tx },
            );
        }
    }
    p.text(c, Align2::CENTER_CENTER, "SC", FontId::proportional(16.8), nm);
}

/// Warm brown / orange / yellow / cream planet colors (zero blue!).
pub fn transit_planet_color(p: Planet) -> Color32 {
    match p {
        Planet::Sun => Color32::from_rgb(245, 140, 32),      // Saffron Orange
        Planet::Moon => Color32::from_rgb(252, 240, 206),    // Warm Ivory Yellow
        Planet::Mars => Color32::from_rgb(220, 74, 42),      // Vermilion Rust
        Planet::Mercury => Color32::from_rgb(214, 162, 74),  // Warm Bronze
        Planet::Jupiter => Color32::from_rgb(250, 212, 46),  // Bright Gold Yellow
        Planet::Venus => Color32::from_rgb(252, 224, 160),   // Soft Champagne
        Planet::Saturn => Color32::from_rgb(168, 120, 78),   // Earthy Umber Brown
        Planet::Rahu => Color32::from_rgb(240, 118, 56),     // Burnt Orange
        Planet::Ketu => Color32::from_rgb(198, 152, 92),     // Antique Ochre
    }
}

/// Warm obsidian-espresso sky Visual Transits wheel (brown/black/orange/yellow palette).
pub fn draw_transit_wheel(ui: &mut egui::Ui, natal_lagna_sign: usize, tchart: &ChartData, cfg: &AppConfig, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let r_out = size * 0.46;
    let r_mid = size * 0.36;
    let r_core = size * 0.095;

    // Deep obsidian-espresso background
    p.rect_filled(rect, 4.0, Color32::from_rgb(18, 12, 8));
    p.circle_stroke(c, r_out, Stroke::new(2.2_f32, Color32::from_rgb(235, 168, 38)));
    p.circle_stroke(c, r_mid, Stroke::new(1.1_f32, Color32::from_rgb(186, 108, 28)));

    // 12 house spokes & labels
    let spoke_st = Stroke::new(1.0_f32, Color32::from_rgb(108, 62, 26));
    for h in 0..12 {
        let ang = -TAU / 4.0 + (h as f32) * (TAU / 12.0);
        let p0 = Pos2::new(c.x + r_core * ang.cos(), c.y + r_core * ang.sin());
        let p1 = Pos2::new(c.x + r_out * ang.cos(), c.y + r_out * ang.sin());
        p.line_segment([p0, p1], spoke_st);

        let mid_ang = ang + TAU / 24.0;
        let lbl_r = (r_out + r_mid) * 0.5;
        let lp = Pos2::new(c.x + lbl_r * mid_ang.cos(), c.y + lbl_r * mid_ang.sin());
        let sign = (natal_lagna_sign + h) % 12;
        p.text(
            lp,
            Align2::CENTER_CENTER,
            format!("{}\n{}", h + 1, i18n::sign_short(sign, cfg.language)),
            FontId::proportional((size * 0.030).clamp(10.2, 13.2)),
            Color32::from_rgb(240, 214, 152),
        );
    }

    // Center golden Earth/Zodiac emblem
    p.circle_filled(c, r_core, Color32::from_rgb(76, 42, 16));
    p.circle_filled(c, r_core * 0.55, Color32::from_rgb(217, 107, 24));
    p.circle_stroke(c, r_core, Stroke::new(1.5_f32, Color32::from_rgb(248, 196, 62)));
    p.text(c, Align2::CENTER_CENTER, "E", FontId::proportional(size * 0.042), Color32::from_rgb(255, 242, 196));

    // Plot each transiting planet with simple angular collision offset so labels never overlap
    let mut placed: Vec<(Pos2, Planet, f32)> = Vec::new();
    for i in 0..9 {
        let pl = Planet::from_index(i);
        let pos_deg = (tchart.planets[i].sidereal_lon - (natal_lagna_sign as f64 * 30.0)).rem_euclid(360.0);
        let ang = -TAU / 4.0 + (pos_deg as f32 / 360.0) * TAU;
        let base_r = r_core + (r_mid - r_core) * (0.28 + ((i % 4) as f32) * 0.19);
        let mut pr = base_r;
        let mut dot = Pos2::new(c.x + pr * ang.cos(), c.y + pr * ang.sin());
        for (other, _, _) in &placed {
            if other.distance(dot) < 22.0 {
                pr = (pr + 20.0).min(r_mid - 14.0);
                dot = Pos2::new(c.x + pr * ang.cos(), c.y + pr * ang.sin());
            }
        }
        let col = transit_planet_color(pl);
        p.circle_filled(dot, 5.2, col);
        p.circle_stroke(dot, 5.2, Stroke::new(0.8_f32, Color32::from_rgb(24, 14, 8)));
        let ly = if placed.iter().any(|(o, _, _)| o.distance(dot) < 28.0 && o.y < dot.y) {
            dot.y + 11.5
        } else {
            dot.y - 11.5
        };
        p.text(
            Pos2::new(dot.x, ly),
            Align2::CENTER_CENTER,
            pl.short(cfg.language),
            FontId::proportional(12.6),
            col,
        );
        placed.push((dot, pl, ang));
    }
    p.text(
        Pos2::new(rect.min.x + 8.0, rect.max.y - 18.0),
        Align2::LEFT_TOP,
        format!("Visual Transits — {}", sign_name(natal_lagna_sign, cfg.language)),
        FontId::proportional(13.2),
        Color32::from_rgb(235, 198, 122),
    );
}
