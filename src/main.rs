#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use astro_explorer::*;

fn main() -> eframe::Result<()> {
    let inner_sz = if std::env::var("ASTRO_QA_SMALL").is_ok() {
        [820.0, 560.0]
    } else {
        [1240.0, 780.0]
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Astro Explorer")
            .with_icon(std::sync::Arc::new(load_window_icon()))
            .with_inner_size(inner_sz)
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Astro Explorer",
        options,
        Box::new(|cc| Ok(Box::new(ui::app::AstroExplorerApp::new(cc)))),
    )
}

#[cfg(test)]
mod qa_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use config::{AppConfig, AyanamshaType, BirthProfile, HouseSystem, Language};

    #[test]
    fn ashtakavarga_totals_337() {
        let p = BirthProfile::default();
        let chart = astro::calculate_chart(&p, AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
        let av = vedic::strength::compute_ashtakavarga(&chart);
        let total: u32 = av.sarva.iter().map(|&x| x as u32).sum();
        assert_eq!(total, 337, "Parashara SAV total must equal 337");
    }

    #[test]
    fn chart_and_dashas_sanity() {
        let p = BirthProfile::default();
        let chart = astro::calculate_chart(&p, AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
        assert!(chart.ayanamsha > 23.0 && chart.ayanamsha < 25.0);
        let ds = vedic::dasha::vimshottari_dashas(&chart, 1.0);
        assert_eq!(ds.len(), 9);
        assert_eq!(ds[0].sub.len(), 9);
        assert_eq!(ds[0].sub[0].sub.len(), 9);
    }

    #[test]
    fn matchmaking_in_range() {
        let a = astro::calculate_chart(&BirthProfile::default(), AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
        let b = astro::calculate_chart(&BirthProfile::partner_default(), AyanamshaType::Lahiri, true, HouseSystem::WholeSign);
        let res = vedic::matchmaking::compute_ashtakoota(&a, &b);
        assert!(res.total >= 0.0 && res.total <= 36.0);
        assert_eq!(res.kootas.len(), 8);
    }

    #[test]
    fn i18n_hindi_and_bengali_scripts() {
        assert_eq!(i18n::planet_name(0, Language::Hindi), "सूर्य");
        assert_eq!(i18n::planet_name(0, Language::Bengali), "সূর্য");
        assert_eq!(i18n::sign_name(0, Language::Hindi), "मेष");
        assert_eq!(i18n::sign_name(0, Language::Bengali), "মেষ");
    }

    #[test]
    fn jkp_round_trip() {
        let tmp = std::env::temp_dir().join("astro_explorer_test.jkp");
        let list = vec![BirthProfile::default(), BirthProfile::partner_default()];
        jkp::save_jkp_db(&tmp, &list).expect("save jkp");
        let rep = jkp::load_jkp_or_db(&tmp).expect("load jkp");
        assert_eq!(rep.profiles.len(), 2);
        assert_eq!(rep.profiles[0].name, list[0].name);
        let _ = std::fs::remove_file(tmp);
    }

    #[test]
    fn real_dbnew_jkd_import() {
        let p = std::path::Path::new("/home/abhirup/Website Projects/crack/dbnew.JKD");
        if p.exists() {
            let rep = jkp::load_jkp_or_db(p).expect("load dbnew.JKD");
            assert_eq!(rep.profiles.len(), 730, "Expected all 730 Person rows from dbnew.JKD");
            assert_eq!(rep.profiles[0].name, "Shruti Gupta");
        }
    }

    #[test]
    fn pdf_export_valid_structure() {
        let cfg = AppConfig::default();
        let chart = astro::calculate_chart(&BirthProfile::default(), cfg.ayanamsha, cfg.true_node, cfg.house_system);
        let bytes = pdf::generate_pdf_bytes(&chart, &cfg);
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.windows(5).any(|w| w == b"%%EOF"));
        assert!(bytes.len() > 4000);
        let _ = std::fs::write(
            "/home/abhirup/.gemini/antigravity/brain/0beda1fa-416f-4cbc-bc10-de51ed168e5f/scratch/sample_astro_explorer.pdf",
            &bytes,
        );
    }
}
