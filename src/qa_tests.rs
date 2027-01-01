//! Comprehensive functional audit tests covering every Astro Explorer module.
use crate::astro::{self, ChartData, Planet, SHODASHVARGA_DEFS};
use crate::cities;
use crate::config::{AppConfig, AyanamshaType, BirthProfile, ChartStyle, HouseSystem, Language, ThemeColors};
use crate::export;
use crate::i18n;
use crate::jkp;
use crate::pdf;
use crate::vedic::{dasha, matchmaking, strength, transits, yogas};
use std::path::Path;

fn sample_chart(ayan: AyanamshaType, true_node: bool, hs: HouseSystem) -> ChartData {
    astro::calculate_chart(&BirthProfile::default(), ayan, true_node, hs)
}

#[test]
fn qa_all_ayanamshas_nodes_and_houses() {
    for ayan in AyanamshaType::ALL {
        for true_node in [true, false] {
            for hs in HouseSystem::ALL {
                let c = sample_chart(ayan, true_node, hs);
                assert!(c.ayanamsha.is_finite() && c.ayanamsha >= 0.0 && c.ayanamsha < 30.0);
                assert!(c.lagna_lon.is_finite() && (0.0..360.0).contains(&c.lagna_lon));
                assert_eq!(c.planets.len(), 9);
                for pp in &c.planets {
                    assert!(pp.sidereal_lon.is_finite() && (0.0..360.0).contains(&pp.sidereal_lon));
                    assert!(pp.deg_in_sign.is_finite() && (0.0..30.0).contains(&pp.deg_in_sign));
                    assert!((1..=12).contains(&pp.house));
                    assert!(pp.sign < 12);
                    assert!(pp.nakshatra_idx < 27);
                    assert!((1..=4).contains(&pp.pada));
                }
                for &cusp in &c.houses {
                    assert!(cusp.is_finite() && (0.0..360.0).contains(&cusp));
                }
                assert_eq!(c.upagrahas.len(), 8);
                for u in &c.upagrahas {
                    assert!(u.lon.is_finite() && (1..=12).contains(&u.house));
                }
            }
        }
    }
}

#[test]
fn qa_all_16_shodashvargas() {
    let c = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
    assert_eq!(SHODASHVARGA_DEFS.len(), 16);
    for &(div, name, purpose) in SHODASHVARGA_DEFS {
        assert!(!name.is_empty() && !purpose.is_empty());
        let (l, ps) = astro::chart_to_varga_signs(&c, div);
        assert!(l < 12, "D{div} lagna sign out of range");
        for &s in &ps {
            assert!(s < 12, "D{div} planet sign out of range");
        }
    }
}

#[test]
fn qa_dashas_and_sade_sati() {
    let c = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
    for scale in [1.0_f64, 80.0 / 120.0] {
        let mahas = dasha::vimshottari_dashas(&c, scale);
        assert_eq!(mahas.len(), 9);
        for m in &mahas {
            assert!(m.end >= m.start);
            assert_eq!(m.sub.len(), 9);
            for a in &m.sub {
                assert!(a.end >= a.start);
                assert_eq!(a.sub.len(), 9);
                for p in &a.sub {
                    assert!(p.end >= p.start);
                }
            }
        }
    }
    let ygs = dasha::yogini_dashas(&c);
    assert_eq!(ygs.len(), 16);
    for y in &ygs {
        assert!(y.end >= y.start && y.years > 0.0);
    }
    // Check all 3 Sade Sati phases + inactive
    assert!(dasha::sade_sati_status(5, 4).unwrap().phase.contains("Rising"));
    assert!(dasha::sade_sati_status(5, 5).unwrap().phase.contains("Peak"));
    assert!(dasha::sade_sati_status(5, 6).unwrap().phase.contains("Setting"));
    assert!(dasha::sade_sati_status(5, 0).is_none());
}

#[test]
fn qa_strength_jaimini_kp_varsha_maitri() {
    let c = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
    let av = strength::compute_ashtakavarga(&c);
    let total: u32 = av.sarva.iter().map(|&x| x as u32).sum();
    assert_eq!(total, 337);
    for pi in 0..7 {
        for s in 0..12 {
            assert!(av.bhinna[pi][s] <= 8);
        }
    }
    let sb = strength::compute_shadbala(&c);
    assert_eq!(sb.len(), 7);
    for r in &sb {
        assert!(r.total_rupas.is_finite() && r.total_rupas > 0.0);
        assert!(r.status == "Strong" || r.status == "Weak");
    }
    let j = strength::compute_jaimini(&c);
    assert_eq!(j.karakas.len(), 7);
    assert!(j.arudha_lagna_sign < 12 && j.upapada_lagna_sign < 12 && j.karakamsha_sign < 12);

    let kp = strength::compute_kp(&c);
    assert_eq!(kp.len(), 10);
    let cusps = strength::compute_kp_cusps(&c);
    assert_eq!(cusps.len(), 12);
    let sigs = strength::compute_kp_significators(&c);
    assert_eq!(sigs.len(), 12);
    for s in &sigs {
        assert!((1..=12).contains(&s.house));
        assert!(!s.significators.is_empty(), "Every house has at least its lord as significator");
    }

    let vp = strength::compute_varshaphal(&c, 2026);
    assert_eq!(vp.sahams.len(), 9);
    assert!((1..=12).contains(&vp.muntha_house));

    for a in Planet::SEVEN {
        for b in Planet::SEVEN {
            let rel = strength::compound_friendship(&c, a, b);
            assert!(["Self", "Best Friend", "Friend", "Neutral", "Enemy", "Bitter Enemy"].contains(&rel));
        }
    }
}

#[test]
fn qa_yogas_transits_matchmaking_cities() {
    let a = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
    let b = astro::calculate_chart(&BirthProfile::partner_default(), AyanamshaType::Lahiri, true, HouseSystem::WholeSign);

    let yh = yogas::detect_yogas(&a);
    assert!(!yh.is_empty());
    let _conjs = yogas::detect_conjunctions(&a);

    let (tc, rows) = transits::compute_transits(&a, 2026, 12, 30, 12, 0);
    assert_eq!(tc.planets.len(), 9);
    assert_eq!(rows.len(), 9);
    for r in rows {
        assert!((1..=12).contains(&r.house_from_lagna));
        assert!((1..=12).contains(&r.house_from_moon));
        assert!(["Favorable", "Neutral", "Challenging"].contains(&r.effect));
    }

    let m = matchmaking::compute_ashtakoota(&a, &b);
    assert_eq!(m.kootas.len(), 8);
    assert!(m.total >= 0.0 && m.total <= 36.0);

    assert!(cities::CITIES.len() >= 80);
    for city in cities::CITIES {
        assert!((-90.0..=90.0).contains(&city.lat));
        assert!((-180.0..=180.0).contains(&city.lon));
        assert!((-12.0..=14.0).contains(&city.tz));
    }
    assert!(!cities::search_cities("kolkata").is_empty());
    assert!(!cities::search_cities("london").is_empty());
}

#[test]
fn qa_dbnew_jkd_all_730_rows_valid_and_chartable() {
    let p = Path::new("/home/abhirup/Website Projects/crack/dbnew.JKD");
    if !p.exists() {
        return;
    }
    let rep = jkp::load_jkp_or_db(p).expect("load dbnew.JKD");
    assert_eq!(rep.profiles.len(), 730);
    let mut bad_dates = 0usize;
    let mut sav_ok = 0usize;
    for (idx, prof) in rep.profiles.iter().enumerate() {
        assert!(!prof.name.trim().is_empty(), "row {idx} empty name");
        assert!(prof.latitude.is_finite() && (-90.0..=90.0).contains(&prof.latitude), "row {idx} bad lat {}", prof.latitude);
        assert!(prof.longitude.is_finite() && (-180.0..=180.0).contains(&prof.longitude), "row {idx} bad lon {}", prof.longitude);
        assert!(prof.tz_offset_hours.is_finite(), "row {idx} bad tz");
        if !(1..=12).contains(&prof.month) || !(1..=31).contains(&prof.day) {
            bad_dates += 1;
        }
        if idx < 40 {
            let c = astro::calculate_chart(prof, AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
            let av = strength::compute_ashtakavarga(&c);
            let total: u32 = av.sarva.iter().map(|&x| x as u32).sum();
            assert_eq!(total, 337, "row {idx} ({}) SAV total != 337", prof.name);
            sav_ok += 1;
        }
    }
    assert_eq!(bad_dates, 0, "All 730 dbnew.JKD rows should have valid month/day");
    assert_eq!(sav_ok, 40);
}

#[test]
fn qa_exports_all_styles_languages_and_watermark() {
    let mut cfg = AppConfig::default();
    cfg.report.watermark_enabled = true;
    cfg.report.watermark_name = "QA Astro Studio".into();
    cfg.report.watermark_phone = "+91 98765 43210".into();
    cfg.report.watermark_address = "Park Street, Kolkata".into();

    let c = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);

    for style in ChartStyle::ALL {
        cfg.chart_style = style;
        let bytes = pdf::generate_pdf_bytes(&c, &cfg);
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.windows(5).any(|w| w == b"%%EOF"));
        let txt_lossy = String::from_utf8_lossy(&bytes);
        assert!(txt_lossy.contains("QA Astro Studio"));
        assert!(txt_lossy.contains("+91 98765 43210"));
        assert!(txt_lossy.contains("Park Street, Kolkata"));
    }

    for lang in Language::ALL {
        cfg.language = lang;
        let html = export::generate_html_report(&c, &cfg);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("QA Astro Studio"));
        assert!(html.contains("+91 98765 43210"));
        assert!(html.contains("Park Street, Kolkata"));
        let txt = export::generate_text_report(&c, &cfg);
        assert!(!txt.is_empty());
        // Verify all i18n tables non-empty
        for i in 0..9 {
            assert!(!i18n::planet_name(i, lang).is_empty());
            assert!(!i18n::planet_short(i, lang).is_empty());
        }
        for s in 0..12 {
            assert!(!i18n::sign_name(s, lang).is_empty());
            assert!(!i18n::sign_short(s, lang).is_empty());
            assert!(!i18n::general_prediction_for_lagna(s, lang).is_empty());
        }
        for n in 0..27 {
            assert!(!i18n::nakshatra_name(n, lang).is_empty());
        }
    }

    // Check watermark disabled omits watermark div
    cfg.report.watermark_enabled = false;
    let html_no_wm = export::generate_html_report(&c, &cfg);
    assert!(!html_no_wm.contains(r#"<div class="wm">"#));
}

#[test]
fn qa_pdf_page_selection() {
    let c = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
    let mut cfg = AppConfig::default();

    // Full default = 6 pages
    assert_eq!(cfg.report.selected_pdf_page_count(), 6);
    let b6 = String::from_utf8_lossy(&pdf::generate_pdf_bytes(&c, &cfg)).into_owned();
    assert!(b6.contains("/Count 6"), "Default full PDF should contain 6 pages");
    assert!(b6.contains("Shodashvarga Divisional Charts"));
    assert!(b6.contains("Ashtakavarga Matrix"));
    assert!(b6.contains("Yogini Dasha"));
    assert!(b6.contains("KP Sign / Star / Sub Lords"));

    // Clear all = 0 pages -> empty PDF bytes
    cfg.report.include_cover = false;
    cfg.report.include_vargas = false;
    cfg.report.include_shodash = false;
    cfg.report.include_ashtakavarga = false;
    cfg.report.include_dasha = false;
    cfg.report.include_shadbala = false;
    cfg.report.include_jaimini_kp = false;
    cfg.report.include_yogas = false;
    assert_eq!(cfg.report.selected_pdf_page_count(), 0);
    assert!(pdf::generate_pdf_bytes(&c, &cfg).is_empty());

    // Single page (Cover only) = /Count 1
    cfg.report.include_cover = true;
    assert_eq!(cfg.report.selected_pdf_page_count(), 1);
    let b1 = String::from_utf8_lossy(&pdf::generate_pdf_bytes(&c, &cfg)).into_owned();
    assert!(b1.contains("/Count 1"));
    assert!(!b1.contains("Shodashvarga Divisional Charts"));

    // Charts only = /Count 2
    cfg.report.include_cover = false;
    cfg.report.include_vargas = true;
    cfg.report.include_shodash = true;
    assert_eq!(cfg.report.selected_pdf_page_count(), 2);
    let b2 = String::from_utf8_lossy(&pdf::generate_pdf_bytes(&c, &cfg)).into_owned();
    assert!(b2.contains("/Count 2"));
    assert!(b2.contains("Shodashvarga Divisional Charts"));
    assert!(!b2.contains("ASTRO EXPLORER) Tj") && !b2.contains("Yogini Dasha"));

    // Compact 3 pages
    cfg.report.include_cover = true;
    cfg.report.include_shodash = false;
    cfg.report.include_shadbala = true;
    assert_eq!(cfg.report.selected_pdf_page_count(), 3);
    let b3 = String::from_utf8_lossy(&pdf::generate_pdf_bytes(&c, &cfg)).into_owned();
    assert!(b3.contains("/Count 3"));
    assert!(b3.contains("Shadbala"));

    // Also dump full 6-page PDF if requested for visual inspection
    if let Ok(out) = std::env::var("ASTRO_QA_DUMP_PDF") {
        let full = AppConfig::default();
        let bytes = pdf::generate_pdf_bytes(&c, &full);
        std::fs::write(&out, bytes).expect("dump pdf");
    }
}

#[test]
fn qa_astrologer_photo_and_details_exports() {
    let icon_path = "/home/abhirup/Website Projects/crack/horoexplorer-rs/assets/icon_256.png";
    let c = sample_chart(AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
    let mut cfg = AppConfig::default();
    cfg.report.display_name = "Pt. Rajesh Sharma".into();
    cfg.report.astrologer_title = "Jyotish Acharya & Vedic Consultant".into();
    cfg.report.display_phone = "+91 98765 43210".into();
    cfg.report.astrologer_email = "sharma.astro@example.com".into();
    cfg.report.display_address = "Salt Lake, Kolkata".into();
    cfg.report.watermark_name = "Pt. Rajesh Sharma".into();
    cfg.report.watermark_phone = "+91 98765 43210".into();
    cfg.report.watermark_address = "Kolkata".into();
    cfg.report.astrologer_photo_path = icon_path.into();
    cfg.report.photo_in_watermark = true;

    let wm = cfg.report.watermark_line();
    assert!(wm.contains("Pt. Rajesh Sharma"));
    assert!(wm.contains("Jyotish Acharya"));
    assert!(wm.contains("sharma.astro@example.com"));

    // PDF embeds both Times-Bold serif font (/F3) and RGB portrait XObjects (/Im1, /Im2)
    let pdf_bytes = pdf::generate_pdf_bytes(&c, &cfg);
    assert!(pdf_bytes.starts_with(b"%PDF-1.4\n"));
    let pdf_txt = String::from_utf8_lossy(&pdf_bytes);
    assert!(pdf_txt.contains("/BaseFont /Times-Bold"));
    assert!(pdf_txt.contains("/Im1 "));
    assert!(pdf_txt.contains("/Im2 "));
    assert!(pdf_txt.contains("Jyotish Acharya"));
    assert!(pdf_txt.contains("sharma.astro@example.com"));

    // HTML embeds inline base64 PNG photo & watermark portrait
    let html = export::generate_html_report(&c, &cfg);
    assert!(html.contains("data:image/png;base64,"));
    assert!(html.contains("wm-photo"));
    assert!(html.contains("astro-photo"));
    assert!(html.contains("Noto Serif"));
    assert!(html.contains("Jyotish Acharya"));

    if let Ok(out) = std::env::var("ASTRO_QA_DUMP_ASTRO_PDF") {
        std::fs::write(&out, &pdf_bytes).expect("dump astro pdf");
    }
}

#[test]
fn qa_all_themes_and_config_roundtrip() {
    let presets = ThemeColors::presets();
    assert_eq!(presets.len(), 5);
    let mut cfg = AppConfig::default();
    for p in presets {
        cfg.theme = p;
        let json = serde_json::to_string(&cfg).expect("serialize config");
        let back: AppConfig = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(back.theme.name, cfg.theme.name);
    }
    // Check backward compatibility when watermark fields are omitted in old JSON
    let mut v: serde_json::Value = serde_json::to_value(AppConfig::default()).unwrap();
    let rep_obj = v.get_mut("report").unwrap().as_object_mut().unwrap();
    rep_obj.remove("watermark_enabled");
    rep_obj.remove("watermark_name");
    rep_obj.remove("watermark_phone");
    rep_obj.remove("watermark_address");
    rep_obj.remove("display_phone");
    let loaded: AppConfig = serde_json::from_value(v).expect("backward compat config");
    assert!(loaded.report.watermark_enabled);
}
