use crate::astro::{chart_to_varga_signs, format_dms, sign_name, ChartData, Planet};
use crate::config::{AppConfig, ChartStyle, Language};
use crate::i18n;
use crate::photo::AstroPhoto;
use crate::vedic::{dasha, strength, yogas};
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::{Path, PathBuf};

/// Pure-Rust, zero-dependency, 100% offline multi-page A4 PDF generator (`%PDF-1.4`).
/// Draws crisp vector Kundali charts (North/South/East Indian styles), custom Page Designer
/// colors, cover page, planetary tables, Dashas, Ashtakavarga, Shadbala, Jaimini, and Yogas.
struct PdfDoc {
    pages: Vec<String>,
    cur: String,
    photo_rgb: Option<(u32, u32, Vec<u8>)>,
    wm_photo_rgb: Option<(u32, u32, Vec<u8>)>,
}

const PAGE_W: f32 = 595.28; // A4 portrait width (pt)
const PAGE_H: f32 = 841.89; // A4 portrait height (pt)

fn pdf_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '°' => out.push_str("\\260"),
            '—' | '–' => out.push('-'),
            '→' => out.push_str("->"),
            '•' => out.push('*'),
            c if c.is_ascii() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

fn rgbf(c: [u8; 3]) -> (f32, f32, f32) {
    (c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0)
}

impl PdfDoc {
    fn new() -> Self {
        Self { pages: Vec::new(), cur: String::new(), photo_rgb: None, wm_photo_rgb: None }
    }

    fn set_photo(&mut self, photo: &AstroPhoto, include_wm: bool) {
        self.photo_rgb = Some((photo.width, photo.height, photo.blended_rgb([255, 255, 255], 1.0)));
        if include_wm {
            self.wm_photo_rgb = Some((photo.width, photo.height, photo.blended_rgb([255, 255, 255], 0.12)));
        }
    }

    fn draw_image(&mut self, name: &str, x: f32, y_top: f32, w: f32, h: f32) {
        let y = PAGE_H - y_top - h;
        let _ = writeln!(self.cur, "q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm {name} Do Q");
    }

    fn text_serif(&mut self, x: f32, y_top: f32, size: f32, col: [u8; 3], s: &str) {
        let y = PAGE_H - y_top;
        self.set_fill(col);
        let _ = writeln!(
            self.cur,
            "BT /F3 {size:.1} Tf {x:.2} {y:.2} Td ({}) Tj ET",
            pdf_esc(s)
        );
    }

    fn text_serif_center(&mut self, cx: f32, y_top: f32, size: f32, col: [u8; 3], s: &str) {
        let est_w = s
            .chars()
            .map(|ch| {
                if ch.is_ascii_uppercase() { 0.66 } else if ch == ' ' { 0.26 } else { 0.48 }
            })
            .sum::<f32>()
            * size;
        self.text_serif(cx - est_w * 0.5, y_top, size, col, s);
    }

    fn next_page(&mut self) {
        if !self.cur.is_empty() {
            self.pages.push(std::mem::take(&mut self.cur));
        }
    }

    fn set_fill(&mut self, c: [u8; 3]) {
        let (r, g, b) = rgbf(c);
        let _ = writeln!(self.cur, "{r:.3} {g:.3} {b:.3} rg");
    }

    fn set_stroke(&mut self, c: [u8; 3], w: f32) {
        let (r, g, b) = rgbf(c);
        let _ = writeln!(self.cur, "{r:.3} {g:.3} {b:.3} RG {w:.2} w");
    }

    fn rect_fill_stroke(&mut self, x: f32, y_top: f32, w: f32, h: f32, fill: [u8; 3], stroke: [u8; 3], lw: f32) {
        let y = PAGE_H - y_top - h;
        self.set_fill(fill);
        self.set_stroke(stroke, lw);
        let _ = writeln!(self.cur, "{x:.2} {y:.2} {w:.2} {h:.2} re B");
    }

    fn rect_fill(&mut self, x: f32, y_top: f32, w: f32, h: f32, fill: [u8; 3]) {
        let y = PAGE_H - y_top - h;
        self.set_fill(fill);
        let _ = writeln!(self.cur, "{x:.2} {y:.2} {w:.2} {h:.2} re f");
    }

    fn rect_stroke(&mut self, x: f32, y_top: f32, w: f32, h: f32, stroke: [u8; 3], lw: f32) {
        let y = PAGE_H - y_top - h;
        self.set_stroke(stroke, lw);
        let _ = writeln!(self.cur, "{x:.2} {y:.2} {w:.2} {h:.2} re S");
    }

    fn line(&mut self, x1: f32, y1_top: f32, x2: f32, y2_top: f32, stroke: [u8; 3], lw: f32) {
        let y1 = PAGE_H - y1_top;
        let y2 = PAGE_H - y2_top;
        self.set_stroke(stroke, lw);
        let _ = writeln!(self.cur, "{x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S");
    }

    fn text(&mut self, x: f32, y_top: f32, size: f32, bold: bool, col: [u8; 3], s: &str) {
        let y = PAGE_H - y_top;
        let font = if bold { "/F2" } else { "/F1" };
        self.set_fill(col);
        let _ = writeln!(
            self.cur,
            "BT {font} {size:.1} Tf {x:.2} {y:.2} Td ({}) Tj ET",
            pdf_esc(s)
        );
    }

    fn text_center(&mut self, cx: f32, y_top: f32, size: f32, bold: bool, col: [u8; 3], s: &str) {
        let est_w = s
            .chars()
            .map(|ch| {
                if ch.is_ascii_uppercase() {
                    if bold { 0.68 } else { 0.64 }
                } else if ch == ' ' {
                    0.28
                } else if bold {
                    0.52
                } else {
                    0.48
                }
            })
            .sum::<f32>()
            * size;
        self.text(cx - est_w * 0.5, y_top, size, bold, col, s);
    }

    fn text_right(&mut self, right_x: f32, y_top: f32, size: f32, bold: bool, col: [u8; 3], s: &str) {
        let est_w = s
            .chars()
            .map(|ch| if ch.is_ascii_uppercase() { 0.62 } else if ch == ' ' { 0.28 } else { 0.48 })
            .sum::<f32>()
            * size;
        self.text(right_x - est_w, y_top, size, bold, col, s);
    }

    fn draw_watermark(&mut self, cfg: &AppConfig) {
        if !cfg.report.watermark_enabled {
            return;
        }
        let wm = cfg.report.watermark_line();
        if wm.is_empty() {
            return;
        }
        // Subtle very soft pale-amber diagonal watermark BEHIND content (won't obscure text!)
        let esc = pdf_esc(&wm);
        let (r, g, b) = rgbf([242, 214, 172]);
        let cos = 0.866_f32; // 30 deg
        let sin = 0.500_f32;
        for (tx, ty) in [(95.0_f32, 165.0_f32), (85.0_f32, 415.0_f32), (95.0_f32, 650.0_f32)] {
            let _ = writeln!(
                self.cur,
                "q {r:.3} {g:.3} {b:.3} rg BT /F2 13.5 Tf {cos:.3} {sin:.3} -{sin:.3} {cos:.3} {tx:.1} {ty:.1} Tm ({esc}) Tj ET Q"
            );
        }
    }

    fn draw_watermark_footer(&mut self, cfg: &AppConfig) {
        if !cfg.report.watermark_enabled {
            return;
        }
        let wm = cfg.report.watermark_line();
        if !wm.is_empty() {
            let footer = format!("Watermark: {wm}");
            self.text_center(PAGE_W * 0.5, PAGE_H - 10.0, 7.2, false, [140, 86, 36], &footer);
        }
    }

    fn draw_page_header(&mut self, cfg: &AppConfig, profile_name: &str, section: &str, page_num: usize) {
        let th = &cfg.theme;
        // Draw watermark FIRST so header, boxes, charts & text render cleanly on top
        self.draw_watermark(cfg);
        self.rect_fill(32.0, 26.0, PAGE_W - 64.0, 26.0, th.table_head_col);
        self.rect_stroke(32.0, 26.0, PAGE_W - 64.0, 26.0, th.top_line_col, 1.0);
        self.text(42.0, 43.0, 11.0, true, th.table_head_text_col, &format!("Astro Explorer  |  {profile_name}"));
        self.text_right(PAGE_W - 42.0, 43.0, 9.5, false, th.table_head_text_col, &format!("{section}  (Page {page_num})"));
        self.line(32.0, PAGE_H - 36.0, PAGE_W - 32.0, PAGE_H - 36.0, th.top_line_col, 0.7);
        self.text(36.0, PAGE_H - 22.0, 8.5, false, th.company_name_col, &cfg.report.display_name);
        self.text_right(PAGE_W - 36.0, PAGE_H - 22.0, 8.5, false, th.company_address_col, &format!("Ph: {}  |  {}", cfg.report.display_phone, cfg.report.display_address));
        self.draw_watermark_footer(cfg);
    }

    fn draw_kundali_vector(
        &mut self,
        x: f32,
        y_top: f32,
        size: f32,
        title: &str,
        lagna_sign: usize,
        p_signs: [usize; 9],
        chart: &ChartData,
        cfg: &AppConfig,
    ) {
        let th = &cfg.theme;
        let lw = (th.kun_line_width * 0.65).max(0.6);
        let bw = (th.kun_border_width * 0.7).max(1.0);

        self.text_center(x + size * 0.5, y_top - 6.0, 10.0, true, th.heading_col, title);
        self.rect_fill_stroke(x, y_top, size, size, th.kun_back, th.kun_border, bw);

        let mut house_lbl: Vec<Vec<String>> = vec![Vec::new(); 12];
        house_lbl[0].push("Asc".into());
        for i in 0..9 {
            let p = Planet::from_index(i);
            let h = (p_signs[i] + 12 - lagna_sign) % 12;
            let mut s = p.short(Language::English).to_string();
            if chart.planets[i].retrograde && !matches!(p, Planet::Rahu | Planet::Ketu) {
                s.push('*');
            }
            house_lbl[h].push(s);
        }

        match cfg.chart_style {
            ChartStyle::NorthIndian => {
                self.line(x, y_top, x + size, y_top + size, th.kun_line, lw);
                self.line(x + size, y_top, x, y_top + size, th.kun_line, lw);
                self.line(x + size * 0.5, y_top, x + size, y_top + size * 0.5, th.kun_line, lw);
                self.line(x + size, y_top + size * 0.5, x + size * 0.5, y_top + size, th.kun_line, lw);
                self.line(x + size * 0.5, y_top + size, x, y_top + size * 0.5, th.kun_line, lw);
                self.line(x, y_top + size * 0.5, x + size * 0.5, y_top, th.kun_line, lw);

                let centers: [(f32, f32); 12] = [
                    (0.50, 0.25), (0.25, 0.11), (0.11, 0.25), (0.24, 0.50),
                    (0.11, 0.75), (0.25, 0.89), (0.50, 0.76), (0.75, 0.89),
                    (0.89, 0.75), (0.76, 0.50), (0.89, 0.25), (0.75, 0.11),
                ];
                let nums: [(f32, f32); 12] = [
                    (0.50, 0.42), (0.25, 0.21), (0.20, 0.26), (0.41, 0.51),
                    (0.20, 0.76), (0.25, 0.81), (0.50, 0.60), (0.75, 0.81),
                    (0.80, 0.76), (0.59, 0.51), (0.80, 0.26), (0.75, 0.21),
                ];
                for h in 0..12 {
                    let snum = ((lagna_sign + h) % 12) + 1;
                    self.text_center(x + size * nums[h].0, y_top + size * nums[h].1, 7.2, true, th.kun_num, &format!("{snum}"));
                    let items = &house_lbl[h];
                    if items.is_empty() {
                        continue;
                    }
                    let is_diamond = matches!(h, 0 | 3 | 6 | 9);
                    let cx = x + size * centers[h].0;
                    let cy = y_top + size * centers[h].1;
                    if items.len() <= 2 || (is_diamond && items.len() <= 3) {
                        self.text_center(cx, cy, 6.8, false, th.kun_text, &items.join(" "));
                    } else {
                        let per_line = if is_diamond { 3 } else { 2 };
                        let lines: Vec<String> = items.chunks(per_line).map(|ch| ch.join(" ")).collect();
                        let font_sz = if lines.len() >= 3 { 5.4 } else { 5.9 };
                        let lh = font_sz + 1.4;
                        let start_y = cy - (lines.len() as f32 - 1.0) * lh * 0.5;
                        for (li, line) in lines.iter().enumerate() {
                            self.text_center(cx, start_y + li as f32 * lh, font_sz, false, th.kun_text, line);
                        }
                    }
                }
            }
            ChartStyle::EastIndian => {
                let cw = size / 3.0;
                for k in 1..3 {
                    self.line(x + k as f32 * cw, y_top, x + k as f32 * cw, y_top + size, th.kun_line, lw);
                    self.line(x, y_top + k as f32 * cw, x + size, y_top + k as f32 * cw, th.kun_line, lw);
                }
                self.line(x, y_top, x + cw, y_top + cw, th.kun_line, lw);
                self.line(x + size, y_top, x + size - cw, y_top + cw, th.kun_line, lw);
                self.line(x, y_top + size, x + cw, y_top + size - cw, th.kun_line, lw);
                self.line(x + size, y_top + size, x + size - cw, y_top + size - cw, th.kun_line, lw);
                self.text_center(x + size * 0.5, y_top + size * 0.5, 8.2, true, th.kun_num, title);

                let mut sp: Vec<Vec<String>> = vec![Vec::new(); 12];
                sp[lagna_sign].push("Asc".into());
                for i in 0..9 {
                    let mut s = Planet::from_index(i).short(Language::English).to_string();
                    if chart.planets[i].retrograde && !matches!(Planet::from_index(i), Planet::Rahu | Planet::Ketu) {
                        s.push('*');
                    }
                    sp[p_signs[i]].push(s);
                }
                let rc: [(f32, f32); 12] = [
                    (0.50, 0.18), (0.22, 0.10), (0.10, 0.22), (0.17, 0.50),
                    (0.10, 0.78), (0.22, 0.90), (0.50, 0.82), (0.78, 0.90),
                    (0.90, 0.78), (0.83, 0.50), (0.90, 0.22), (0.78, 0.10),
                ];
                for s in 0..12 {
                    let cx = x + size * rc[s].0;
                    let cy = y_top + size * rc[s].1;
                    self.text_center(cx, cy - 5.0, 5.8, true, th.kun_num, i18n::sign_short(s, Language::English));
                    if !sp[s].is_empty() {
                        self.text_center(cx, cy + 5.0, 6.2, false, th.kun_text, &sp[s].join(" "));
                    }
                }
            }
            ChartStyle::SouthIndian => {
                let cw = size / 4.0;
                for k in 1..4 {
                    self.line(x + k as f32 * cw, y_top, x + k as f32 * cw, y_top + size, th.kun_line, lw);
                    self.line(x, y_top + k as f32 * cw, x + size, y_top + k as f32 * cw, th.kun_line, lw);
                }
                self.rect_fill_stroke(x + cw, y_top + cw, cw * 2.0, cw * 2.0, th.kun_back, th.kun_line, lw);
                self.text_center(x + size * 0.5, y_top + size * 0.5, 9.0, true, th.kun_num, title);
                const CELLS: [(usize, usize); 12] = [
                    (1, 0), (2, 0), (3, 0), (3, 1),
                    (3, 2), (3, 3), (2, 3), (1, 3),
                    (0, 3), (0, 2), (0, 1), (0, 0),
                ];
                let mut sp: Vec<Vec<String>> = vec![Vec::new(); 12];
                sp[lagna_sign].push("Asc".into());
                for i in 0..9 {
                    sp[p_signs[i]].push(Planet::from_index(i).short(Language::English).into());
                }
                for s in 0..12 {
                    let (gx, gy) = CELLS[s];
                    let cx = x + gx as f32 * cw + 3.0;
                    let cy = y_top + gy as f32 * cw + 10.0;
                    self.text(cx, cy, 6.5, true, th.kun_num, i18n::sign_short(s, Language::English));
                    self.text(cx, cy + 12.0, 6.8, false, th.kun_text, &sp[s].join(" "));
                }
            }
        }
    }

    fn finish(mut self) -> Vec<u8> {
        self.next_page();
        let n_pages = self.pages.len();
        // Fixed objects:
        // 1: Catalog, 2: Pages, 3: F1 (Helvetica), 4: F2 (Helvetica-Bold), 5: F3 (Times-Bold)
        // Optional image XObjects follow before Page objects.
        let mut out = Vec::<u8>::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = vec![0usize];

        let push_obj = |body: &str, out: &mut Vec<u8>, offsets: &mut Vec<usize>| -> usize {
            let id = offsets.len();
            offsets.push(out.len());
            out.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
            id
        };
        let push_bin_stream = |dict: &str, data: &[u8], out: &mut Vec<u8>, offsets: &mut Vec<usize>| -> usize {
            let id = offsets.len();
            offsets.push(out.len());
            out.extend_from_slice(format!("{id} 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len()).as_bytes());
            out.extend_from_slice(data);
            out.extend_from_slice(b"\nendstream\nendobj\n");
            id
        };

        let _ = push_obj("<< /Type /Catalog /Pages 2 0 R >>", &mut out, &mut offsets);
        // Reserve object 2 slot; fill after we know page IDs
        offsets.push(0);
        let _ = push_obj("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>", &mut out, &mut offsets);
        let _ = push_obj("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>", &mut out, &mut offsets);
        let _ = push_obj("<< /Type /Font /Subtype /Type1 /BaseFont /Times-Bold /Encoding /WinAnsiEncoding >>", &mut out, &mut offsets);

        let mut xobj_entries = Vec::new();
        if let Some((w, h, ref rgb)) = self.photo_rgb {
            let im1 = push_bin_stream(
                &format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8"),
                rgb,
                &mut out,
                &mut offsets,
            );
            xobj_entries.push(format!("/Im1 {im1} 0 R"));
        }
        if let Some((w, h, ref rgb)) = self.wm_photo_rgb {
            let im2 = push_bin_stream(
                &format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8"),
                rgb,
                &mut out,
                &mut offsets,
            );
            xobj_entries.push(format!("/Im2 {im2} 0 R"));
        }
        let xobj_res = if xobj_entries.is_empty() {
            String::new()
        } else {
            format!(" /XObject << {} >>", xobj_entries.join(" "))
        };

        let mut page_ids = Vec::with_capacity(n_pages);
        for content in &self.pages {
            let page_id = offsets.len();
            let stream_id = page_id + 1;
            page_ids.push(page_id);
            push_obj(
                &format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W:.2} {PAGE_H:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >>{xobj_res} >> /Contents {stream_id} 0 R >>"
                ),
                &mut out,
                &mut offsets,
            );
            let bytes = content.as_bytes();
            let stream_obj = format!("<< /Length {} >>\nstream\n{content}\nendstream", bytes.len());
            push_obj(&stream_obj, &mut out, &mut offsets);
        }

        // Write object 2 (Pages) now and patch its byte offset
        let kids: Vec<String> = page_ids.iter().map(|id| format!("{id} 0 R")).collect();
        offsets[2] = out.len();
        out.extend_from_slice(
            format!("2 0 obj\n<< /Type /Pages /Kids [{}] /Count {n_pages} >>\nendobj\n", kids.join(" ")).as_bytes(),
        );

        let xref_pos = out.len();
        let total_objs = offsets.len();
        out.extend_from_slice(format!("xref\n0 {total_objs}\n").as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for off in &offsets[1..] {
            out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!("trailer\n<< /Size {total_objs} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n").as_bytes(),
        );
        out
    }
}

pub fn generate_pdf_bytes(chart: &ChartData, cfg: &AppConfig) -> Vec<u8> {
    let mut doc = PdfDoc::new();
    let th = &cfg.theme;
    let rp = &cfg.report;
    let en = Language::English;
    let mut page_num = 0usize;
    let mut started = false;

    let has_photo = !rp.astrologer_photo_path.trim().is_empty()
        && Path::new(rp.astrologer_photo_path.trim()).exists();
    if has_photo {
        if let Ok(ph) = AstroPhoto::load_square(Path::new(rp.astrologer_photo_path.trim()), 128) {
            doc.set_photo(&ph, rp.watermark_enabled && rp.photo_in_watermark);
        }
    }
    let has_cover_photo = doc.photo_rgb.is_some();
    let has_wm_photo = doc.wm_photo_rgb.is_some();

    let mut begin_page = |doc: &mut PdfDoc| -> usize {
        if started {
            doc.next_page();
        } else {
            started = true;
        }
        page_num += 1;
        if has_wm_photo {
            // Subtle faded astrologer portrait watermark in bottom-right corner behind content
            doc.draw_image("/Im2", PAGE_W - 148.0, PAGE_H - 188.0, 108.0, 108.0);
        }
        page_num
    };

    // ===== PAGE: COVER PAGE & BIRTH DETAILS =====
    if rp.include_cover {
        let _ = begin_page(&mut doc);
        doc.draw_watermark(cfg);
        doc.rect_stroke(24.0, 24.0, PAGE_W - 48.0, PAGE_H - 48.0, th.circle_border_col, 2.5);
        doc.rect_stroke(30.0, 30.0, PAGE_W - 60.0, PAGE_H - 60.0, th.top_line_col, 0.8);
        doc.rect_fill(34.0, 34.0, PAGE_W - 68.0, 110.0, th.top_logo_back_col);
        doc.text_serif_center(PAGE_W * 0.5, 79.0, 29.0, th.heading_col, "ASTRO EXPLORER");
        doc.text_center(PAGE_W * 0.5, 110.0, 14.0, false, th.sub_head_col, &rp.report_title);
        doc.line(70.0, 152.0, PAGE_W - 70.0, 152.0, th.top_line_col, 1.5);

        doc.text_serif_center(PAGE_W * 0.5, 220.0, 24.0, th.per_name_col, &chart.profile.name);
        let p = &chart.panchang;
        let mut rows = vec![
            ("Date of Birth", format!("{:04}-{:02}-{:02}", chart.profile.year, chart.profile.month, chart.profile.day)),
            ("Time of Birth", format!("{:02}:{:02}:{:02} (GMT {:+.2} hrs)", chart.profile.hour, chart.profile.minute, chart.profile.second, chart.profile.tz_offset_hours)),
            ("Place of Birth", format!("{}, {}", chart.profile.place, chart.profile.country)),
            ("Coordinates", format!("Lat {:.4}  |  Lon {:.4}", chart.profile.latitude, chart.profile.longitude)),
            ("Lagna (Ascendant)", format!("{} {}", sign_name(chart.lagna_sign, en), format_dms(chart.lagna_deg_in_sign))),
            ("Moon Sign (Rasi)", sign_name(chart.planets[1].sign, en).to_string()),
            ("Birth Nakshatra", format!("{} (Pada {})", chart.planets[1].nakshatra, chart.planets[1].pada)),
        ];
        if rp.include_panchang {
            rows.push(("Panchang", format!("{} {} | {} | {} | {}", p.paksha, p.tithi_name, p.vara, p.yoga_name, p.karana_name)));
        }
        rows.push(("Ayanamsha", format!("{} ({})", chart.ayanamsha_mode.label(), format_dms(chart.ayanamsha))));
        rows.push(("House System", chart.house_system.label().to_string()));

        let box_h = 26.0 + rows.len() as f32 * 19.5;
        doc.rect_fill_stroke(76.0, 255.0, PAGE_W - 152.0, box_h, th.table_back_col, th.top_line_col, 1.0);
        let mut y = 282.0;
        for (k, v) in rows {
            doc.text(94.0, y, 10.5, true, th.heading_col, k);
            doc.text(230.0, y, 10.5, false, th.norm_text_col, &v);
            y += 19.5;
        }

        let (d1_l, d1_p) = chart_to_varga_signs(chart, 1);
        doc.draw_kundali_vector(PAGE_W * 0.5 - 92.0, 515.0, 184.0, "Janma Kundali (D1)", d1_l, d1_p, chart, cfg);

        doc.line(70.0, 718.0, PAGE_W - 70.0, 718.0, th.top_line_col, 1.0);
        let mut contact_parts = Vec::new();
        if !rp.display_phone.trim().is_empty() {
            contact_parts.push(format!("Ph: {}", rp.display_phone.trim()));
        }
        if !rp.astrologer_email.trim().is_empty() {
            contact_parts.push(rp.astrologer_email.trim().to_string());
        }
        if !rp.display_address.trim().is_empty() {
            contact_parts.push(rp.display_address.trim().to_string());
        }
        let contact_line = contact_parts.join("  |  ");
        if has_cover_photo {
            let px = 82.0;
            let py = 728.0;
            doc.rect_fill_stroke(px - 2.0, py - 2.0, 62.0, 62.0, [255, 249, 230], th.circle_border_col, 1.5);
            doc.draw_image("/Im1", px, py, 58.0, 58.0);
            doc.text_serif(158.0, 744.0, 14.0, th.company_name_col, &rp.display_name);
            let mut next_y = 760.0;
            if !rp.astrologer_title.trim().is_empty() {
                doc.text(158.0, next_y, 9.8, true, th.sub_head_col, rp.astrologer_title.trim());
                next_y += 14.0;
            }
            doc.text(158.0, next_y, 8.8, false, th.company_address_col, &contact_line);
        } else {
            doc.text_serif_center(PAGE_W * 0.5, 744.0, 14.5, th.company_name_col, &rp.display_name);
            let mut next_y = 761.0;
            if !rp.astrologer_title.trim().is_empty() {
                doc.text_center(PAGE_W * 0.5, next_y, 10.0, true, th.sub_head_col, rp.astrologer_title.trim());
                next_y += 14.0;
            }
            doc.text_center(PAGE_W * 0.5, next_y, 9.2, false, th.company_address_col, &contact_line);
        }
        doc.draw_watermark_footer(cfg);
    }

    // ===== PAGE: CHARTS & PLANETARY POSITIONS =====
    if rp.include_vargas {
        let pn = begin_page(&mut doc);
        doc.draw_page_header(cfg, &chart.profile.name, "Charts & Planetary Positions", pn);
        let (d1_l, d1_p) = chart_to_varga_signs(chart, 1);
        let (d9_l, d9_p) = chart_to_varga_signs(chart, 9);
        let (d10_l, d10_p) = chart_to_varga_signs(chart, 10);
        doc.draw_kundali_vector(36.0, 86.0, 166.0, "D1 Rasi (Lagna)", d1_l, d1_p, chart, cfg);
        doc.draw_kundali_vector(214.0, 86.0, 166.0, "D9 Navamsa", d9_l, d9_p, chart, cfg);
        doc.draw_kundali_vector(392.0, 86.0, 166.0, "D10 Dasamsa", d10_l, d10_p, chart, cfg);

        doc.text(36.0, 290.0, 13.0, true, th.heading_col, "Planetary Positions (Sidereal)");
        doc.rect_fill_stroke(36.0, 300.0, PAGE_W - 72.0, 20.0, th.table_head_col, th.top_line_col, 0.8);
        let cols_x = [42.0, 114.0, 194.0, 270.0, 314.0, 424.0, 480.0];
        for (cx, h) in cols_x.iter().zip(["Planet", "Sign", "Degree", "H", "Nakshatra (P)", "Lord", "Dignity"]) {
            doc.text(*cx, 314.0, 9.0, true, th.table_head_text_col, h);
        }
        let mut ty = 320.0;
        let draw_row = |doc: &mut PdfDoc, y_top: f32, vals: [&str; 7], alt: bool| {
            if alt {
                doc.rect_fill(36.0, y_top, PAGE_W - 72.0, 18.0, [246, 244, 238]);
            }
            doc.rect_stroke(36.0, y_top, PAGE_W - 72.0, 18.0, [190, 190, 190], 0.4);
            for (cx, v) in cols_x.iter().zip(vals.iter()) {
                doc.text(*cx, y_top + 12.5, 8.8, false, th.norm_text_col, v);
            }
        };
        draw_row(
            &mut doc,
            ty,
            [
                "Lagna",
                sign_name(chart.lagna_sign, en),
                &format_dms(chart.lagna_deg_in_sign),
                "1",
                &format!("{} ({})", chart.lagna_nakshatra, chart.lagna_pada),
                "-",
                "Asc",
            ],
            false,
        );
        ty += 18.0;
        for (i, pp) in chart.planets.iter().enumerate() {
            let dig = if pp.retrograde && !matches!(pp.planet, Planet::Rahu | Planet::Ketu) {
                format!("{} (R)", pp.dignity)
            } else {
                pp.dignity.to_string()
            };
            draw_row(
                &mut doc,
                ty,
                [
                    pp.planet.name(en),
                    sign_name(pp.sign, en),
                    &format_dms(pp.deg_in_sign),
                    &format!("{}", pp.house),
                    &format!("{} ({})", pp.nakshatra, pp.pada),
                    pp.nakshatra_lord.name(en),
                    &dig,
                ],
                i % 2 == 1,
            );
            ty += 18.0;
        }

        if rp.include_predictions {
            doc.text(36.0, 535.0, 13.0, true, th.heading_col, "General Lagna Overview");
            doc.rect_fill_stroke(36.0, 545.0, PAGE_W - 72.0, 62.0, th.table_back_col, th.top_line_col, 0.8);
            let pred = i18n::general_prediction_for_lagna(chart.lagna_sign, en);
            let mut line_buf = String::new();
            let mut py = 564.0;
            for word in pred.split_whitespace() {
                if line_buf.len() + word.len() > 86 {
                    doc.text(46.0, py, 9.5, false, th.norm_text_col, &line_buf);
                    line_buf.clear();
                    py += 14.0;
                }
                if !line_buf.is_empty() { line_buf.push(' '); }
                line_buf.push_str(word);
            }
            if !line_buf.is_empty() {
                doc.text(46.0, py, 9.5, false, th.norm_text_col, &line_buf);
            }
        }

        // Compact SAV summary row at bottom of page 2 when ashtakavarga is enabled
        if rp.include_ashtakavarga {
            let av = strength::compute_ashtakavarga(chart);
            doc.text(36.0, 636.0, 13.0, true, th.heading_col, "Sarvashtakavarga Summary (Total Bindus = 337)");
            let sw = (PAGE_W - 72.0) / 12.0;
            for s in 0..12 {
                let sx = 36.0 + s as f32 * sw;
                doc.rect_fill_stroke(sx, 646.0, sw, 18.0, th.table_head_col, th.top_line_col, 0.6);
                doc.text_center(sx + sw * 0.5, 658.5, 8.0, true, th.table_head_text_col, i18n::sign_short(s, en));
                doc.rect_fill_stroke(sx, 664.0, sw, 20.0, th.table_back_col, [180, 180, 180], 0.5);
                doc.text_center(sx + sw * 0.5, 678.0, 9.5, true, th.norm_text_col, &format!("{}", av.sarva[s]));
            }
        }
    }

    // ===== PAGE: SHODASHVARGA DIVISIONAL CHARTS =====
    if rp.include_shodash {
        let pn = begin_page(&mut doc);
        doc.draw_page_header(cfg, &chart.profile.name, "Shodashvarga Divisional Charts", pn);
        let divs: [(u8, &str); 9] = [
            (2, "D2 Hora"),
            (3, "D3 Drekkana"),
            (4, "D4 Chaturthamsa"),
            (7, "D7 Saptamsa"),
            (12, "D12 Dwadasamsa"),
            (16, "D16 Shodasamsa"),
            (20, "D20 Vimsamsa"),
            (24, "D24 Chaturvimsamsa"),
            (60, "D60 Shastiamsa"),
        ];
        let chart_sz = 160.0;
        let gap_x = 21.0;
        let gap_y = 48.0;
        for (idx, (div, title)) in divs.iter().enumerate() {
            let col = (idx % 3) as f32;
            let row = (idx / 3) as f32;
            let x = 36.0 + col * (chart_sz + gap_x);
            let y_top = 86.0 + row * (chart_sz + gap_y);
            let (vl, vp) = chart_to_varga_signs(chart, *div);
            doc.draw_kundali_vector(x, y_top, chart_sz, title, vl, vp, chart, cfg);
        }
    }

    // ===== PAGE: BHAVA, UPAGRAHAS & ASHTAKAVARGA =====
    if rp.include_ashtakavarga {
        let pn = begin_page(&mut doc);
        doc.draw_page_header(cfg, &chart.profile.name, "Bhava, Upagrahas & Ashtakavarga", pn);

        // Bhava Cusps (left)
        doc.text(36.0, 74.0, 12.5, true, th.heading_col, "Bhava Cusps");
        let mut by = 84.0;
        doc.rect_fill_stroke(36.0, by, 250.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
        doc.text(44.0, by + 12.5, 8.8, true, th.table_head_text_col, "House");
        doc.text(104.0, by + 12.5, 8.8, true, th.table_head_text_col, "Sign");
        doc.text(192.0, by + 12.5, 8.8, true, th.table_head_text_col, "Cusp");
        by += 18.0;
        for (i, &lon) in chart.houses.iter().enumerate() {
            doc.rect_stroke(36.0, by, 250.0, 16.0, [190, 190, 190], 0.4);
            doc.text(44.0, by + 11.5, 8.4, false, th.norm_text_col, &format!("H{}", i + 1));
            doc.text(104.0, by + 11.5, 8.4, false, th.norm_text_col, sign_name((lon / 30.0).floor() as usize % 12, en));
            doc.text(192.0, by + 11.5, 8.4, false, th.norm_text_col, &format_dms(lon));
            by += 16.0;
        }

        // Upagrahas (right)
        doc.text(306.0, 74.0, 12.5, true, th.heading_col, "Upagrahas & Minor Points");
        let mut uy = 84.0;
        doc.rect_fill_stroke(306.0, uy, 253.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
        doc.text(314.0, uy + 12.5, 8.8, true, th.table_head_text_col, "Upagraha");
        doc.text(398.0, uy + 12.5, 8.8, true, th.table_head_text_col, "Sign");
        doc.text(468.0, uy + 12.5, 8.8, true, th.table_head_text_col, "Deg");
        doc.text(528.0, uy + 12.5, 8.8, true, th.table_head_text_col, "H");
        uy += 18.0;
        for u in &chart.upagrahas {
            doc.rect_stroke(306.0, uy, 253.0, 16.0, [190, 190, 190], 0.4);
            doc.text(314.0, uy + 11.5, 8.2, false, th.norm_text_col, u.name);
            doc.text(398.0, uy + 11.5, 8.2, false, th.norm_text_col, sign_name(u.sign, en));
            doc.text(468.0, uy + 11.5, 8.2, false, th.norm_text_col, &format_dms(u.deg_in_sign));
            doc.text(528.0, uy + 11.5, 8.2, false, th.norm_text_col, &format!("H{}", u.house));
            uy += 16.0;
        }

        // Full Bhinnashtakavarga + Sarvashtakavarga Matrix
        let av = strength::compute_ashtakavarga(chart);
        let mut ay = 325.0;
        doc.text(36.0, ay, 13.0, true, th.heading_col, "Ashtakavarga Matrix (7 BAV + SAV Total = 337)");
        ay += 12.0;
        let label_w = 64.0;
        let sum_w = 40.0;
        let sw = (PAGE_W - 72.0 - label_w - sum_w) / 12.0;
        doc.rect_fill_stroke(36.0, ay, label_w, 20.0, th.table_head_col, th.top_line_col, 0.6);
        doc.text(42.0, ay + 13.5, 8.5, true, th.table_head_text_col, "Planet");
        for s in 0..12 {
            let sx = 36.0 + label_w + s as f32 * sw;
            doc.rect_fill_stroke(sx, ay, sw, 20.0, th.table_head_col, th.top_line_col, 0.6);
            doc.text_center(sx + sw * 0.5, ay + 13.5, 8.0, true, th.table_head_text_col, i18n::sign_short(s, en));
        }
        let sum_x = 36.0 + label_w + 12.0 * sw;
        doc.rect_fill_stroke(sum_x, ay, sum_w, 20.0, th.table_head_col, th.top_line_col, 0.6);
        doc.text_center(sum_x + sum_w * 0.5, ay + 13.5, 8.5, true, th.table_head_text_col, "Sum");
        ay += 20.0;
        for (pi, &pl) in Planet::SEVEN.iter().enumerate() {
            let row_sum: u32 = av.bhinna[pi].iter().map(|&v| v as u32).sum();
            if pi % 2 == 1 {
                doc.rect_fill(36.0, ay, PAGE_W - 72.0, 20.0, [246, 244, 238]);
            }
            doc.rect_stroke(36.0, ay, label_w, 20.0, [185, 185, 185], 0.4);
            doc.text(42.0, ay + 13.5, 8.8, true, th.norm_text_col, pl.name(en));
            for s in 0..12 {
                let sx = 36.0 + label_w + s as f32 * sw;
                doc.rect_stroke(sx, ay, sw, 20.0, [185, 185, 185], 0.4);
                doc.text_center(sx + sw * 0.5, ay + 13.5, 8.8, false, th.norm_text_col, &format!("{}", av.bhinna[pi][s]));
            }
            doc.rect_stroke(sum_x, ay, sum_w, 20.0, [185, 185, 185], 0.4);
            doc.text_center(sum_x + sum_w * 0.5, ay + 13.5, 8.8, true, th.norm_text_col, &format!("{row_sum}"));
            ay += 20.0;
        }
        // SAV Total row
        let sav_total: u32 = av.sarva.iter().map(|&v| v as u32).sum();
        doc.rect_fill_stroke(36.0, ay, label_w, 22.0, th.table_head_col, th.top_line_col, 0.7);
        doc.text(42.0, ay + 14.5, 9.2, true, th.table_head_text_col, "SAV Total");
        for s in 0..12 {
            let sx = 36.0 + label_w + s as f32 * sw;
            doc.rect_fill_stroke(sx, ay, sw, 22.0, th.table_back_col, th.top_line_col, 0.7);
            doc.text_center(sx + sw * 0.5, ay + 14.5, 9.2, true, th.heading_col, &format!("{}", av.sarva[s]));
        }
        doc.rect_fill_stroke(sum_x, ay, sum_w, 22.0, th.table_head_col, th.top_line_col, 0.7);
        doc.text_center(sum_x + sum_w * 0.5, ay + 14.5, 9.2, true, th.table_head_text_col, &format!("{sav_total}"));
    }

    // ===== PAGE: VIMSHOTTARI & YOGINI DASHAS =====
    if rp.include_dasha {
        let pn = begin_page(&mut doc);
        doc.draw_page_header(cfg, &chart.profile.name, "Dashas (Vimshottari & Yogini)", pn);

        let mahas = dasha::vimshottari_dashas(chart, 1.0);
        doc.text(36.0, 74.0, 12.5, true, th.heading_col, "Vimshottari Mahadasha Timeline");
        let mut dy = 84.0;
        doc.rect_fill_stroke(36.0, dy, 250.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
        doc.text(42.0, dy + 12.5, 8.8, true, th.table_head_text_col, "Lord");
        doc.text(110.0, dy + 12.5, 8.8, true, th.table_head_text_col, "Start -> End");
        doc.text(242.0, dy + 12.5, 8.8, true, th.table_head_text_col, "Yrs");
        dy += 18.0;
        for m in &mahas {
            doc.rect_stroke(36.0, dy, 250.0, 16.0, [190, 190, 190], 0.4);
            doc.text(42.0, dy + 11.5, 8.4, false, th.norm_text_col, m.lord.name(en));
            doc.text(110.0, dy + 11.5, 8.0, false, th.norm_text_col, &format!("{} -> {}", m.start, m.end));
            doc.text(242.0, dy + 11.5, 8.0, false, th.norm_text_col, &format!("{:.1}", m.years));
            dy += 16.0;
        }

        // First Mahadasha Antardashas on right
        if let Some(first_m) = mahas.first() {
            doc.text(306.0, 74.0, 12.5, true, th.heading_col, &format!("{} Antardashas", first_m.lord.name(en)));
            let mut ay = 84.0;
            doc.rect_fill_stroke(306.0, ay, 253.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
            doc.text(312.0, ay + 12.5, 8.8, true, th.table_head_text_col, "Sub Lord");
            doc.text(384.0, ay + 12.5, 8.8, true, th.table_head_text_col, "Start -> End");
            ay += 18.0;
            for a in &first_m.sub {
                doc.rect_stroke(306.0, ay, 253.0, 16.0, [190, 190, 190], 0.4);
                doc.text(312.0, ay + 11.5, 8.4, false, th.norm_text_col, a.lord.name(en));
                doc.text(384.0, ay + 11.5, 8.0, false, th.norm_text_col, &format!("{} -> {}", a.start, a.end));
                ay += 16.0;
            }
        }

        // Yogini Dasha Table
        let mut yy = 278.0;
        doc.text(36.0, yy, 12.5, true, th.heading_col, "Yogini Dasha (36-Year Cycle)");
        yy += 10.0;
        doc.rect_fill_stroke(36.0, yy, PAGE_W - 72.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
        let y_cols = [44.0, 136.0, 224.0, 326.0, 428.0];
        for (cx, h) in y_cols.iter().zip(["Yogini", "Lord", "Start", "End", "Years"]) {
            doc.text(*cx, yy + 12.5, 8.8, true, th.table_head_text_col, h);
        }
        yy += 18.0;
        for (i, yg) in dasha::yogini_dashas(chart).into_iter().enumerate() {
            if i % 2 == 1 {
                doc.rect_fill(36.0, yy, PAGE_W - 72.0, 16.0, [246, 244, 238]);
            }
            doc.rect_stroke(36.0, yy, PAGE_W - 72.0, 16.0, [190, 190, 190], 0.4);
            let vals = [yg.name.to_string(), yg.lord.to_string(), yg.start.to_string(), yg.end.to_string(), format!("{:.2}", yg.years)];
            for (cx, v) in y_cols.iter().zip(vals.iter()) {
                doc.text(*cx, yy + 11.5, 8.4, false, th.norm_text_col, v);
            }
            yy += 16.0;
        }
    }

    // ===== PAGE: SHADBALA, JAIMINI, KP & YOGAS =====
    if rp.include_shadbala || rp.include_jaimini_kp || rp.include_yogas {
        let pn = begin_page(&mut doc);
        doc.draw_page_header(cfg, &chart.profile.name, "Strength, Jaimini, KP & Yogas", pn);
        let mut cy = 74.0;

        if rp.include_jaimini_kp {
            doc.text(36.0, cy, 12.5, true, th.heading_col, "Jaimini Chara Karakas");
            let jm = strength::compute_jaimini(chart);
            let mut jy = cy + 10.0;
            doc.rect_fill_stroke(36.0, jy, 250.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
            doc.text(42.0, jy + 12.5, 8.8, true, th.table_head_text_col, "Karaka");
            doc.text(120.0, jy + 12.5, 8.8, true, th.table_head_text_col, "Planet");
            doc.text(184.0, jy + 12.5, 8.8, true, th.table_head_text_col, "Sign");
            jy += 18.0;
            for k in &jm.karakas {
                doc.rect_stroke(36.0, jy, 250.0, 16.0, [190, 190, 190], 0.4);
                doc.text(42.0, jy + 11.5, 8.2, false, th.norm_text_col, k.code);
                doc.text(120.0, jy + 11.5, 8.2, false, th.norm_text_col, k.planet.name(en));
                doc.text(184.0, jy + 11.5, 8.2, false, th.norm_text_col, sign_name(k.sign, en));
                jy += 16.0;
            }
            doc.text(
                36.0,
                jy + 14.0,
                8.4,
                false,
                th.norm_text_col,
                &format!(
                    "AL: {} | UL: {} | Karakamsha: {}",
                    sign_name(jm.arudha_lagna_sign, en),
                    sign_name(jm.upapada_lagna_sign, en),
                    sign_name(jm.karakamsha_sign, en)
                ),
            );

            // KP Planets (right)
            doc.text(306.0, cy, 12.5, true, th.heading_col, "KP Sign / Star / Sub Lords");
            let mut ky = cy + 10.0;
            doc.rect_fill_stroke(306.0, ky, 253.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
            doc.text(312.0, ky + 12.5, 8.4, true, th.table_head_text_col, "Body");
            doc.text(392.0, ky + 12.5, 8.4, true, th.table_head_text_col, "Sign");
            doc.text(446.0, ky + 12.5, 8.4, true, th.table_head_text_col, "Star");
            doc.text(500.0, ky + 12.5, 8.4, true, th.table_head_text_col, "Sub");
            ky += 18.0;
            for r in strength::compute_kp(chart) {
                doc.rect_stroke(306.0, ky, 253.0, 15.0, [190, 190, 190], 0.4);
                doc.text(312.0, ky + 10.8, 7.6, false, th.norm_text_col, &r.label);
                doc.text(392.0, ky + 10.8, 7.6, false, th.norm_text_col, r.sign_lord.short(en));
                doc.text(446.0, ky + 10.8, 7.6, false, th.norm_text_col, r.star_lord.short(en));
                doc.text(500.0, ky + 10.8, 7.6, true, th.norm_text_col, r.sub_lord.short(en));
                ky += 15.0;
            }
            cy = jy.max(ky) + 32.0;
        }

        if rp.include_shadbala {
            doc.text(36.0, cy, 12.5, true, th.heading_col, "Shadbala (6-Fold Planetary Strength)");
            cy += 10.0;
            doc.rect_fill_stroke(36.0, cy, PAGE_W - 72.0, 18.0, th.table_head_col, th.top_line_col, 0.6);
            let sx_cols = [42.0, 108.0, 162.0, 210.0, 258.0, 314.0, 382.0, 428.0, 468.0, 506.0];
            for (cx, h) in sx_cols.iter().zip(["Planet", "Sthana", "Dig", "Kala", "Chesta", "Naisarg.", "Drik", "Rupas", "Req", "Status"]) {
                doc.text(*cx, cy + 12.5, 8.2, true, th.table_head_text_col, h);
            }
            cy += 18.0;
            for r in strength::compute_shadbala(chart) {
                doc.rect_stroke(36.0, cy, PAGE_W - 72.0, 16.0, [190, 190, 190], 0.4);
                let vals = [
                    r.planet.name(en).to_string(),
                    format!("{:.1}", r.sthana),
                    format!("{:.1}", r.dig),
                    format!("{:.1}", r.kala),
                    format!("{:.1}", r.chesta),
                    format!("{:.1}", r.naisargika),
                    format!("{:.1}", r.drik),
                    format!("{:.2}", r.total_rupas),
                    format!("{:.1}", r.min_required_rupas),
                    r.status.to_string(),
                ];
                for (cx, v) in sx_cols.iter().zip(vals.iter()) {
                    doc.text(*cx, cy + 11.5, 8.1, false, th.norm_text_col, v);
                }
                cy += 16.0;
            }
            cy += 28.0;
        }

        if rp.include_yogas {
            doc.text(36.0, cy, 12.5, true, th.heading_col, "Detected Vedic Yogas");
            cy += 16.0;
            for yh in yogas::detect_yogas(chart).into_iter().take(12) {
                if cy > PAGE_H - 64.0 {
                    break;
                }
                doc.text(42.0, cy, 9.2, true, th.sub_head_col, &format!("* {} [{}]", yh.name, yh.strength));
                cy += 12.5;
                let desc = if yh.description.len() > 105 {
                    format!("{}...", &yh.description[..102])
                } else {
                    yh.description
                };
                doc.text(50.0, cy, 8.2, false, th.norm_text_col, &desc);
                cy += 16.0;
            }
        }
    }

    if !started {
        return Vec::new();
    }
    doc.finish()
}

pub fn save_pdf_file(filename: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let dir = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Documents").join("AstroExplorer"))
        .unwrap_or_else(|| PathBuf::from("."));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(filename);
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}
