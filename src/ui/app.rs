use crate::astro::{
    calculate_chart, chart_to_varga_signs, format_dms, sign_name, ChartData, Planet,
};
use crate::cities::search_cities;
use crate::config::{
    AppConfig, AyanamshaType, BirthProfile, ChartStyle, HouseSystem, Language, ThemeColors,
};
use crate::export::{generate_html_report, generate_text_report};
use crate::i18n;
use crate::jkp;
use crate::pdf;
use crate::photo::AstroPhoto;
use crate::ui::kundali::{
    draw_kundali, draw_sudarshan_chakra, draw_transit_wheel, transit_planet_color,
};
use crate::vedic::{dasha, matchmaking, strength, transits, yogas};
use chrono::{Datelike, Duration, Local, NaiveDateTime, Timelike};
use eframe::egui::{
    self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Pos2,
    RichText, Rounding, ScrollArea, Sense, Stroke, Ui, Vec2,
};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

// Warm Vedic Brown / Black / Orange / Yellow palette (no blue!)
const NAVY: Color32 = Color32::from_rgb(31, 18, 9);           // Espresso Brown-Black
const GOLD: Color32 = Color32::from_rgb(242, 183, 5);         // Golden Yellow
const CHROME_BG: Color32 = Color32::from_rgb(244, 232, 206);  // Warm Yellow-Cream Chrome
const CARD_BG: Color32 = Color32::from_rgb(254, 249, 234);    // Warm Ivory Yellow Card
const CARD_BORDER: Color32 = Color32::from_rgb(192, 148, 86); // Warm Ochre-Brown Border
const RIBBON_BG: Color32 = Color32::from_rgb(56, 32, 16);     // Rich Chocolate Brown
const RIBBON_BTN: Color32 = Color32::from_rgb(86, 50, 24);    // Warm Umber Brown
const RIBBON_ACTIVE: Color32 = Color32::from_rgb(217, 107, 24); // Vibrant Burnt Orange

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppScreen {
    Entry,
    Viewer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppMode {
    Horoscope,
    Marriage,
    Varshaphala,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptionsTab {
    City,
    Country,
    Ayanamsha,
    YourDetails,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransitUnit {
    Minutes,
    Hour,
    Days,
    Months,
    Years,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Topic {
    Details,
    Lagna,
    Shodash1,
    Shodash2,
    Shodash3,
    Shodash4,
    Bhava,
    Upgraha,
    BhinAsht1,
    BhinAsht2,
    Ashtak,
    Maitri,
    Sudarshan,
    Karakas,
    Shani,
    Shadbala,
    Conjunct,
    Vimsot,
    Pratyantar,
    Tribhagi,
    Yogini,
    Predictions,
    KP,
    Jaimini,
    Transits,
    Marriage,
    Varshaphal,
    Export,
}

impl Topic {
    const RIBBON: &[Topic] = &[
        Topic::Details,
        Topic::Lagna,
        Topic::Shodash1,
        Topic::Shodash2,
        Topic::Shodash3,
        Topic::Shodash4,
        Topic::Bhava,
        Topic::Upgraha,
        Topic::BhinAsht1,
        Topic::BhinAsht2,
        Topic::Ashtak,
        Topic::Maitri,
        Topic::Sudarshan,
        Topic::Karakas,
        Topic::Shani,
        Topic::Shadbala,
        Topic::Conjunct,
        Topic::Vimsot,
        Topic::Pratyantar,
        Topic::Tribhagi,
        Topic::Yogini,
        Topic::Predictions,
        Topic::KP,
        Topic::Jaimini,
        Topic::Transits,
        Topic::Marriage,
        Topic::Varshaphal,
        Topic::Export,
    ];

    fn short_label(self, lang: Language) -> &'static str {
        match self {
            Topic::Details => i18n::tr(lang, "Details", "विवरण", "বিবরণ"),
            Topic::Lagna => i18n::tr(lang, "Lagna", "लग्न", "লগ্ন"),
            Topic::Shodash1 => i18n::tr(lang, "Shodash-1", "षोडश-1", "ষোড়শ-১"),
            Topic::Shodash2 => i18n::tr(lang, "Shodash-2", "षोडश-2", "ষোড়শ-২"),
            Topic::Shodash3 => i18n::tr(lang, "Shodash-3", "षोडश-3", "ষোড়শ-৩"),
            Topic::Shodash4 => i18n::tr(lang, "Shodash-4", "षोडश-4", "ষোড়শ-৪"),
            Topic::Bhava => i18n::tr(lang, "Bhava", "भाव", "ভাব"),
            Topic::Upgraha => i18n::tr(lang, "Upgraha", "उपग्रह", "উপগ্রহ"),
            Topic::BhinAsht1 => i18n::tr(lang, "Bhin Asht-1", "भिन्नाष्टक-1", "ভিন্নাষ্টক-১"),
            Topic::BhinAsht2 => i18n::tr(lang, "Bhin Asht-2", "भिन्नाष्टक-2", "ভিন্নাষ্টক-২"),
            Topic::Ashtak => i18n::tr(lang, "Ashtak", "अष्टक", "অষ্টক"),
            Topic::Maitri => i18n::tr(lang, "Maitri", "मैत्री", "মৈত্রী"),
            Topic::Sudarshan => i18n::tr(lang, "Sudarshan", "सुदर्शन", "সুদর্শন"),
            Topic::Karakas => i18n::tr(lang, "Karakas", "कारक", "কারক"),
            Topic::Shani => i18n::tr(lang, "Shani", "शनि", "শনি"),
            Topic::Shadbala => i18n::tr(lang, "Shadbala", "षड्बल", "ষড়বল"),
            Topic::Conjunct => i18n::tr(lang, "Conjunct", "युति", "যুতি"),
            Topic::Vimsot => i18n::tr(lang, "Vimsot", "विंशोत्तरी", "বিংশোত্তরী"),
            Topic::Pratyantar => i18n::tr(lang, "Pratyantar", "प्रत्यंतर", "প্রত্যন্তর"),
            Topic::Tribhagi => i18n::tr(lang, "Tribhagi", "त्रिभागी", "ত্রিভাগী"),
            Topic::Yogini => i18n::tr(lang, "Yogini", "योगिनी", "যোগিনী"),
            Topic::Predictions => i18n::tr(lang, "Predictions", "फलादेश", "ফলাফল"),
            Topic::KP => "KP",
            Topic::Jaimini => i18n::tr(lang, "Jaimini", "जैमिनी", "জৈমিনী"),
            Topic::Transits => i18n::tr(lang, "Transits", "गोचर", "গোচর"),
            Topic::Marriage => i18n::tr(lang, "Marriage", "विवाह", "বিবাহ"),
            Topic::Varshaphal => i18n::tr(lang, "Varshaphal", "वर्षफल", "বর্ষফল"),
            Topic::Export => i18n::tr(lang, "Export/PDF", "निर्यात/PDF", "PDF/এক্সপোর্ট"),
        }
    }

    fn full_label(self, lang: Language) -> &'static str {
        match self {
            Topic::Details => i18n::tr(lang, "General Details & Cover Page", "सामान्य विवरण एवं आवरण पृष्ठ", "সাধারণ বিবরণ ও প্রচ্ছদ"),
            Topic::Lagna => i18n::tr(lang, "Lagna & Planet Positions", "लग्न एवं ग्रह स्थिति", "লগ্ন ও গ্রহ অবস্থান"),
            Topic::Shodash1 => i18n::tr(lang, "Shodash Kundlis-1 (D1, D2, D3, D4)", "षोडश वर्ग-1 (D1, D2, D3, D4)", "ষোড়শ কোষ্ঠী-১ (D1, D2, D3, D4)"),
            Topic::Shodash2 => i18n::tr(lang, "Shodash Kundlis-2 (D7, D9, D10, D12)", "षोडश वर्ग-2 (D7, D9, D10, D12)", "ষোড়শ কোষ্ঠী-২ (D7, D9, D10, D12)"),
            Topic::Shodash3 => i18n::tr(lang, "Shodash Kundlis-3 (D16, D20, D24, D27)", "षोडश वर्ग-3 (D16, D20, D24, D27)", "ষোড়শ কোষ্ঠী-৩ (D16, D20, D24, D27)"),
            Topic::Shodash4 => i18n::tr(lang, "Shodash Kundlis-4 (D30, D40, D45, D60)", "षोडश वर्ग-4 (D30, D40, D45, D60)", "ষোড়শ কোষ্ঠী-৪ (D30, D40, D45, D60)"),
            Topic::Bhava => i18n::tr(lang, "Bhava Table & Chalit Chart", "भाव तालिका एवं चलित चक्र", "ভাব তালিকা ও চলিত চক্র"),
            Topic::Upgraha => i18n::tr(lang, "Upagrahas & Minor Planets", "उपग्रह एवं सूक्ष्म बिन्दु", "উপগ্রহ ও অপ্রধান গ্রহ"),
            Topic::BhinAsht1 => i18n::tr(lang, "Bhinnashtakvarga 1 (Sun–Mercury)", "भिन्नाष्टकवर्ग-1 (सूर्य–बुध)", "ভিন্নাষ্টকবর্গ-১ (সূর্য–বুধ)"),
            Topic::BhinAsht2 => i18n::tr(lang, "Bhinnashtakvarga 2 (Jupiter–Saturn)", "भिन्नाष्टकवर्ग-2 (गुरु–शनि)", "ভিন্নাষ্টকবর্গ-২ (বৃহস্পতি–শনি)"),
            Topic::Ashtak => i18n::tr(lang, "Sarvashtakavarga (Total Bindus)", "सर्वाष्टकवर्ग (कुल बिन्दु)", "সর্বাষ্টকবর্গ (মোট বিন্দু)"),
            Topic::Maitri => i18n::tr(lang, "Panchadha Maitri (Friendship)", "पंचधा मैत्री चक्र", "পঞ্চধা মৈত্রী চক্র"),
            Topic::Sudarshan => i18n::tr(lang, "Sudarshan Chakra (3-Ring)", "सुदर्शन चक्र (त्रि-वलय)", "সুদর্শন চক্র (ত্রি-বলয়)"),
            Topic::Karakas => i18n::tr(lang, "Karakas & Nakshatra Details", "कारक एवं नक्षत्र विवरण", "কারক ও নক্ষত্র বিবরণ"),
            Topic::Shani => i18n::tr(lang, "Shani & Sade Sati Analysis", "शनि एवं साढ़ेसाती विचार", "শনি ও সাড়েসাতি বিচার"),
            Topic::Shadbala => i18n::tr(lang, "Shadbala (6-Fold Strength)", "षड्बल (ग्रह बल)", "ষড়বল (গ্রহ বল)"),
            Topic::Conjunct => i18n::tr(lang, "Planetary Conjunctions", "ग्रह युति विचार", "গ্রহ যুতি বিচার"),
            Topic::Vimsot => i18n::tr(lang, "Vimshottari Dasha (Maha/Antar)", "विंशोत्तरी दशा (महा/अंतर)", "বিংশোত্তরী দশা (মহা/অন্তর)"),
            Topic::Pratyantar => i18n::tr(lang, "Pratyantar Dasha (3-Level)", "प्रत्यंतर दशा", "প্রত্যন্তর দশা"),
            Topic::Tribhagi => i18n::tr(lang, "Tribhagi Dasha (80-Year)", "त्रिभागी दशा (80 वर्ष)", "ত্রিভাগী দশা (৮০ বছর)"),
            Topic::Yogini => i18n::tr(lang, "Yogini Dasha (36-Year)", "योगिनी दशा (36 वर्ष)", "যোগিনী দশা (৩৬ বছর)"),
            Topic::Predictions => i18n::tr(lang, "General & Yoga Predictions", "सामान्य एवं योग फलादेश", "সাধারণ ও যোগ ফলাফল"),
            Topic::KP => i18n::tr(lang, "KP System (Longitudes & Significators)", "कृष्णमूर्ति पद्धति (KP)", "কৃষ্ণমূর্তি পদ্ধতি (KP)"),
            Topic::Jaimini => i18n::tr(lang, "Jaimini System (Karakas & Arudhas)", "जैमिनी पद्धति (कारक/आरूढ़)", "জৈমিনী পদ্ধতি (কারক/আরূঢ়)"),
            Topic::Transits => i18n::tr(lang, "Visual Transits (Gochara)", "दृश्य गोचर चक्र", "দৃশ্য গোচর চক্র"),
            Topic::Marriage => i18n::tr(lang, "Marriage Match (Ashtakoota / 36)", "विवाह मिलान (अष्टकूट / 36)", "বিবাহ মিলন (অষ্টকূট / ৩৬)"),
            Topic::Varshaphal => i18n::tr(lang, "Varshaphal (Annual & Sahams)", "वर्षफल एवं सहम", "বর্ষফল ও সহম"),
            Topic::Export => i18n::tr(lang, "Export PDF / HTML (SVG) / Text", "PDF / HTML / टेक्स्ट निर्यात", "PDF / HTML / টেক্সট এক্সপোর্ট"),
        }
    }
}

fn display_family() -> FontFamily {
    FontFamily::Name("display".into())
}

fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

fn load_indic_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    // Bundled OFL Noto font suite (Latin + Devanagari + Bengali, Regular/SemiBold/Serif Bold)
    const SANS_REG: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
    const SANS_SB: &[u8] = include_bytes!("../../assets/fonts/NotoSans-SemiBold.ttf");
    const SERIF_BOLD: &[u8] = include_bytes!("../../assets/fonts/NotoSerif-Bold.ttf");
    const DEVA_REG: &[u8] = include_bytes!("../../assets/fonts/NotoSansDevanagari-Regular.ttf");
    const DEVA_BOLD: &[u8] = include_bytes!("../../assets/fonts/NotoSansDevanagari-Bold.ttf");
    const BENG_REG: &[u8] = include_bytes!("../../assets/fonts/NotoSansBengali-Regular.ttf");
    const BENG_BOLD: &[u8] = include_bytes!("../../assets/fonts/NotoSansBengali-Bold.ttf");

    for (name, bytes) in [
        ("noto_sans", SANS_REG),
        ("noto_sans_sb", SANS_SB),
        ("noto_serif_b", SERIF_BOLD),
        ("noto_deva", DEVA_REG),
        ("noto_deva_b", DEVA_BOLD),
        ("noto_beng", BENG_REG),
        ("noto_beng_b", BENG_BOLD),
    ] {
        fonts.font_data.insert(name.to_owned(), FontData::from_static(bytes));
    }

    // Proportional body: Noto Sans Regular first, then Indic fallbacks, then egui built-in symbols
    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, "noto_sans".into());
    prop.insert(1, "noto_deva".into());
    prop.insert(2, "noto_beng".into());

    // Monospace keeps built-in Hack first, with Indic fallbacks
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.push("noto_deva".into());
    mono.push("noto_beng".into());

    // SemiBold UI family (buttons, labels, chart text)
    fonts.families.insert(
        semibold_family(),
        vec!["noto_sans_sb".into(), "noto_deva_b".into(), "noto_beng_b".into(), "noto_sans".into()],
    );

    // Display Serif Bold family (titles, cover page, headings, astrologer name)
    fonts.families.insert(
        display_family(),
        vec!["noto_serif_b".into(), "noto_deva_b".into(), "noto_beng_b".into(), "noto_sans_sb".into()],
    );

    ctx.set_fonts(fonts);
    // Apply refined typography hierarchy (+20% readable scale)
    ctx.style_mut(|style| {
        for (ts, fid) in style.text_styles.iter_mut() {
            fid.size *= 1.20;
            if matches!(ts, egui::TextStyle::Heading) {
                fid.family = display_family();
            }
        }
        style.spacing.item_spacing = Vec2::new(8.0, 5.0);
    });
}

/// Draws the embedded high-res Astro Explorer logo texture (with vector fallback).
fn draw_brand_emblem(ui: &mut Ui, logo: Option<&egui::TextureHandle>, size: f32) {
    if let Some(tex) = logo {
        ui.add(egui::Image::new((tex.id(), Vec2::splat(size))).rounding(Rounding::same(size * 0.16)));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let r = size * 0.46;
    p.circle_filled(c, r, NAVY);
    p.circle_stroke(c, r, Stroke::new(2.0_f32, GOLD));
    p.circle_filled(c, r * 0.24, GOLD);
}

fn load_logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    const RGBA: &[u8] = include_bytes!("../../assets/icon_128.rgba");
    let img = egui::ColorImage::from_rgba_unmultiplied([128, 128], RGBA);
    ctx.load_texture("astro_explorer_logo", img, egui::TextureOptions::LINEAR)
}

fn card_frame(dark: bool) -> egui::Frame {
    egui::Frame::none()
        .fill(if dark { Color32::from_rgb(30, 21, 14) } else { CARD_BG })
        .stroke(Stroke::new(1.0_f32, if dark { Color32::from_rgb(112, 72, 34) } else { CARD_BORDER }))
        .rounding(Rounding::same(5.0))
        .inner_margin(Margin::same(12.0))
}

fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(3.0))
        .inner_margin(Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).strong().size(13.2));
        });
}

pub struct AstroExplorerApp {
    cfg: AppConfig,
    screen: AppScreen,
    mode: AppMode,
    profile: BirthProfile,
    partner: BirthProfile,
    chart: ChartData,
    partner_chart: ChartData,
    topic: Topic,
    history: Vec<Topic>,
    hist_idx: usize,
    status_msg: String,
    city_query: String,
    partner_city_query: String,
    saved_profiles: Vec<(String, PathBuf)>,
    profile_search: String,
    time_pm: bool,
    selected_maha: usize,
    selected_antar: usize,
    varsha_year: i32,
    t_dt: NaiveDateTime,
    t_unit: TransitUnit,
    t_factor: i64,
    t_playing: bool,
    t_last_tick: Instant,
    show_options: bool,
    options_tab: OptionsTab,
    show_page_designer: bool,
    show_kundli_designer: bool,
    show_db_manager: bool,
    show_pdf_dialog: bool,
    show_about: bool,
    db_path_input: String,
    db_status: String,
    discovered_dbs: Vec<PathBuf>,
    new_scheme_name: String,
    export_preview: String,
    logo_tex: egui::TextureHandle,
    astro_photo_tex: Option<egui::TextureHandle>,
    astro_photo_loaded_path: String,
}

impl AstroExplorerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_indic_fonts(&cc.egui_ctx);
        let logo_tex = load_logo_texture(&cc.egui_ctx);
        let cfg = AppConfig::load();
        let profile = BirthProfile::default();
        let partner = BirthProfile::partner_default();
        let chart = calculate_chart(&profile, cfg.ayanamsha, cfg.true_node, cfg.house_system);
        let partner_chart = calculate_chart(&partner, cfg.ayanamsha, cfg.true_node, cfg.house_system);
        let now = Local::now();
        let time_pm = profile.hour >= 12;
        let discovered_dbs = jkp::discover_local_databases();
        let mut app = Self {
            cfg,
            screen: AppScreen::Entry,
            mode: AppMode::Horoscope,
            profile,
            partner,
            chart,
            partner_chart,
            topic: Topic::Lagna,
            history: vec![Topic::Lagna],
            hist_idx: 0,
            status_msg: "Offline Ready — Astro Explorer".into(),
            city_query: String::new(),
            partner_city_query: String::new(),
            saved_profiles: BirthProfile::list_saved(),
            profile_search: String::new(),
            time_pm,
            selected_maha: 0,
            selected_antar: 0,
            varsha_year: now.year(),
            t_dt: now.naive_local(),
            t_unit: TransitUnit::Days,
            t_factor: 1,
            t_playing: false,
            t_last_tick: Instant::now(),
            show_options: false,
            options_tab: OptionsTab::Ayanamsha,
            show_page_designer: false,
            show_kundli_designer: false,
            show_db_manager: false,
            show_pdf_dialog: false,
            show_about: false,
            db_path_input: String::new(),
            db_status: "Select or enter a .jkp / .mdb / .json database file.".into(),
            discovered_dbs,
            new_scheme_name: "My Custom Theme".into(),
            export_preview: String::new(),
            logo_tex,
            astro_photo_tex: None,
            astro_photo_loaded_path: String::new(),
        };
        if let Ok(qa) = std::env::var("ASTRO_QA_PAGE") {
            app.apply_qa_state(&qa);
        }
        app.reload_astro_photo(&cc.egui_ctx);
        app
    }

    fn reload_astro_photo(&mut self, ctx: &egui::Context) {
        let path_str = self.cfg.report.astrologer_photo_path.trim().to_string();
        if path_str == self.astro_photo_loaded_path {
            return;
        }
        self.astro_photo_loaded_path = path_str.clone();
        if path_str.is_empty() {
            self.astro_photo_tex = None;
            return;
        }
        match AstroPhoto::load_square(std::path::Path::new(&path_str), 160) {
            Ok(ap) => {
                let img = egui::ColorImage::from_rgba_unmultiplied([ap.width as usize, ap.height as usize], &ap.rgba);
                self.astro_photo_tex = Some(ctx.load_texture("astrologer_photo", img, egui::TextureOptions::LINEAR));
            }
            Err(e) => {
                self.astro_photo_tex = None;
                self.status_msg = format!("Photo error: {e}");
            }
        }
    }

    fn pick_astro_photo_action(&mut self, ctx: &egui::Context) {
        if let Some(p) = jkp::pick_open_file(
            "Select Astrologer Photo / Logo",
            &[("Image Files", "*.png *.jpg *.jpeg *.bmp *.webp *.PNG *.JPG *.JPEG *.BMP *.WEBP")],
        ) {
            self.cfg.report.astrologer_photo_path = p.display().to_string();
            self.astro_photo_loaded_path.clear();
            self.reload_astro_photo(ctx);
            let _ = self.cfg.save();
            if self.astro_photo_tex.is_some() {
                self.status_msg = format!("Astrologer photo added: {}", p.display());
            }
        }
    }

    fn apply_qa_state(&mut self, spec: &str) {
        if let Ok(l) = std::env::var("ASTRO_QA_LANG") {
            self.cfg.language = match l.as_str() {
                "hi" => Language::Hindi,
                "bn" => Language::Bengali,
                _ => Language::English,
            };
        }
        if let Ok(st) = std::env::var("ASTRO_QA_STYLE") {
            self.cfg.chart_style = match st.as_str() {
                "south" => ChartStyle::SouthIndian,
                "east" => ChartStyle::EastIndian,
                _ => ChartStyle::NorthIndian,
            };
        }
        if std::env::var("ASTRO_QA_DARK").is_ok() {
            self.cfg.theme.dark_mode = true;
        }
        if let Ok(photo) = std::env::var("ASTRO_QA_PHOTO") {
            self.cfg.report.display_name = "Pt. Rajesh Sharma".into();
            self.cfg.report.astrologer_title = "Jyotish Acharya & Vedic Consultant".into();
            self.cfg.report.display_phone = "+91 98765 43210".into();
            self.cfg.report.astrologer_email = "sharma.astro@example.com".into();
            self.cfg.report.display_address = "Salt Lake, Kolkata".into();
            self.cfg.report.watermark_name = "Pt. Rajesh Sharma".into();
            self.cfg.report.watermark_phone = "+91 98765 43210".into();
            self.cfg.report.watermark_address = "Kolkata".into();
            self.cfg.report.astrologer_photo_path = photo;
            self.cfg.report.photo_in_watermark = true;
        }
        match spec {
            "entry" => self.screen = AppScreen::Entry,
            "dlg_page_designer" => {
                self.screen = AppScreen::Viewer;
                self.show_page_designer = true;
            }
            "dlg_kundli_designer" => {
                self.screen = AppScreen::Viewer;
                self.show_kundli_designer = true;
            }
            "dlg_db_manager" => {
                self.screen = AppScreen::Entry;
                self.show_db_manager = true;
            }
            "dlg_options" => {
                self.screen = AppScreen::Entry;
                self.show_options = true;
                self.options_tab = OptionsTab::YourDetails;
            }
            "dlg_options_city" => {
                self.screen = AppScreen::Entry;
                self.show_options = true;
                self.options_tab = OptionsTab::City;
            }
            "dlg_options_ayan" => {
                self.screen = AppScreen::Entry;
                self.show_options = true;
                self.options_tab = OptionsTab::Ayanamsha;
            }
            "dlg_pdf_export" => {
                self.screen = AppScreen::Viewer;
                self.show_pdf_dialog = true;
            }
            "dlg_about" => {
                self.screen = AppScreen::Entry;
                self.show_about = true;
            }
            other => {
                self.screen = AppScreen::Viewer;
                self.topic = match other {
                    "details" => Topic::Details,
                    "lagna" => Topic::Lagna,
                    "shodash1" => Topic::Shodash1,
                    "shodash2" => Topic::Shodash2,
                    "shodash3" => Topic::Shodash3,
                    "shodash4" => Topic::Shodash4,
                    "bhava" => Topic::Bhava,
                    "upagraha" => Topic::Upgraha,
                    "bhinasht1" => Topic::BhinAsht1,
                    "bhinasht2" => Topic::BhinAsht2,
                    "ashtak" => Topic::Ashtak,
                    "maitri" => Topic::Maitri,
                    "sudarshan" => Topic::Sudarshan,
                    "karakas" => Topic::Karakas,
                    "shani" => Topic::Shani,
                    "shadbala" => Topic::Shadbala,
                    "conjunct" => Topic::Conjunct,
                    "vimsot" => Topic::Vimsot,
                    "pratyantar" => Topic::Pratyantar,
                    "tribhagi" => Topic::Tribhagi,
                    "yogini" => Topic::Yogini,
                    "predictions" => Topic::Predictions,
                    "kp" => Topic::KP,
                    "jaimini" => Topic::Jaimini,
                    "transits" => Topic::Transits,
                    "marriage" => Topic::Marriage,
                    "varshaphal" => Topic::Varshaphal,
                    "export" => Topic::Export,
                    _ => Topic::Lagna,
                };
            }
        }
    }

    fn recompute(&mut self) {
        self.chart = calculate_chart(&self.profile, self.cfg.ayanamsha, self.cfg.true_node, self.cfg.house_system);
        self.partner_chart = calculate_chart(&self.partner, self.cfg.ayanamsha, self.cfg.true_node, self.cfg.house_system);
    }

    fn navigate_to(&mut self, t: Topic) {
        if self.topic == t {
            return;
        }
        self.topic = t;
        self.history.truncate(self.hist_idx + 1);
        self.history.push(t);
        self.hist_idx = self.history.len() - 1;
    }

    fn go_back(&mut self) {
        if self.hist_idx > 0 {
            self.hist_idx -= 1;
            self.topic = self.history[self.hist_idx];
        }
    }

    fn go_forward(&mut self) {
        if self.hist_idx + 1 < self.history.len() {
            self.hist_idx += 1;
            self.topic = self.history[self.hist_idx];
        }
    }

    fn apply_visuals(&self, ctx: &egui::Context) {
        let mut v = if self.cfg.theme.dark_mode {
            let mut d = egui::Visuals::dark();
            d.panel_fill = Color32::from_rgb(22, 15, 10);
            d.window_fill = Color32::from_rgb(28, 19, 13);
            d.extreme_bg_color = Color32::from_rgb(16, 10, 7);
            d.faint_bg_color = Color32::from_rgb(38, 26, 17);
            d.widgets.noninteractive.bg_fill = Color32::from_rgb(28, 19, 13);
            d.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(96, 62, 28));
            d.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(246, 232, 204));
            d.widgets.inactive.bg_fill = Color32::from_rgb(48, 33, 20);
            d.widgets.inactive.weak_bg_fill = Color32::from_rgb(48, 33, 20);
            d.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(112, 74, 34));
            d.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(248, 234, 206));
            d.widgets.hovered.bg_fill = Color32::from_rgb(76, 48, 24);
            d.widgets.hovered.weak_bg_fill = Color32::from_rgb(76, 48, 24);
            d.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, GOLD);
            d.widgets.active.bg_fill = RIBBON_ACTIVE;
            d.widgets.active.weak_bg_fill = RIBBON_ACTIVE;
            d.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
            d.widgets.inactive.rounding = Rounding::same(3.0);
            d.widgets.hovered.rounding = Rounding::same(3.0);
            d.widgets.active.rounding = Rounding::same(3.0);
            d.window_stroke = Stroke::new(1.2_f32, Color32::from_rgb(168, 108, 38));
            d
        } else {
            let mut l = egui::Visuals::light();
            l.panel_fill = CHROME_BG;
            l.window_fill = CHROME_BG;
            l.extreme_bg_color = Color32::from_rgb(255, 252, 240);
            l.faint_bg_color = Color32::from_rgb(248, 236, 208);
            l.widgets.inactive.bg_fill = Color32::from_rgb(242, 228, 198);
            l.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 228, 198);
            l.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(176, 134, 78));
            l.widgets.hovered.bg_fill = Color32::from_rgb(252, 224, 156);
            l.widgets.hovered.weak_bg_fill = Color32::from_rgb(252, 224, 156);
            l.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, RIBBON_ACTIVE);
            l.widgets.inactive.rounding = Rounding::same(3.0);
            l.widgets.hovered.rounding = Rounding::same(3.0);
            l.widgets.active.rounding = Rounding::same(3.0);
            l.window_stroke = Stroke::new(1.2_f32, Color32::from_rgb(148, 96, 42));
            l
        };
        v.selection.bg_fill = RIBBON_ACTIVE;
        v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        ctx.set_visuals(v);
    }

    fn safe_stem(&self) -> String {
        let s: String = self
            .profile
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        if s.is_empty() { "native".into() } else { s }
    }

    fn export_pdf_action(&mut self) {
        self.show_pdf_dialog = true;
    }

    fn run_pdf_export_now(&mut self) {
        let count = self.cfg.report.selected_pdf_page_count();
        if count == 0 {
            self.status_msg = "Select at least one PDF page first.".into();
            return;
        }
        let default = AppConfig::export_dir().join(format!("{}_AstroExplorer.pdf", self.safe_stem()));
        let Some(dest) = jkp::pick_save_file("Export PDF Report", &default) else {
            self.status_msg = "PDF export cancelled".into();
            return;
        };
        let bytes = pdf::generate_pdf_bytes(&self.chart, &self.cfg);
        if bytes.is_empty() {
            self.status_msg = "No pages selected for PDF export.".into();
            return;
        }
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = self.cfg.save();
        match fs::write(&dest, &bytes) {
            Ok(_) => {
                self.show_pdf_dialog = false;
                self.status_msg = format!("PDF saved ({count} page(s)): {}", dest.display());
            }
            Err(e) => self.status_msg = format!("PDF error: {e}"),
        }
    }

    fn export_html_action(&mut self) {
        let default = AppConfig::export_dir().join(format!("{}_AstroExplorer.html", self.safe_stem()));
        let Some(dest) = jkp::pick_save_file("Export HTML / SVG Report", &default) else {
            self.status_msg = "HTML export cancelled".into();
            return;
        };
        let html = generate_html_report(&self.chart, &self.cfg);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match fs::write(&dest, html) {
            Ok(_) => self.status_msg = format!("HTML saved: {}", dest.display()),
            Err(e) => self.status_msg = format!("HTML error: {e}"),
        }
    }

    fn export_txt_action(&mut self) {
        let default = AppConfig::export_dir().join(format!("{}_AstroExplorer.txt", self.safe_stem()));
        let Some(dest) = jkp::pick_save_file("Export Text Report", &default) else {
            self.status_msg = "TXT export cancelled".into();
            return;
        };
        let txt = generate_text_report(&self.chart, &self.cfg);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match fs::write(&dest, txt) {
            Ok(_) => self.status_msg = format!("TXT saved: {}", dest.display()),
            Err(e) => self.status_msg = format!("TXT error: {e}"),
        }
    }

    fn export_jkp_action(&mut self) {
        let mut list: Vec<BirthProfile> = BirthProfile::list_saved()
            .into_iter()
            .filter_map(|(_, p)| BirthProfile::load_from_path(&p).ok())
            .collect();
        if !list.iter().any(|p| p.name.eq_ignore_ascii_case(&self.profile.name)) {
            list.push(self.profile.clone());
        }
        let default = AppConfig::export_dir().join("astro_explorer_db.jkp");
        let Some(dest) = jkp::pick_save_file("Save Database (.jkp)", &default) else {
            self.status_msg = "DB export cancelled".into();
            return;
        };
        match jkp::save_jkp_db(&dest, &list) {
            Ok(p) => {
                self.discovered_dbs = jkp::discover_local_databases();
                self.db_status = format!("Exported {} profile(s) to {}", list.len(), p.display());
                self.status_msg = format!("Saved .jkp DB ({} profiles): {}", list.len(), p.display());
            }
            Err(e) => {
                self.db_status = format!("Export failed: {e}");
                self.status_msg = format!("DB error: {e}");
            }
        }
    }

    fn import_db_path(&mut self, path: &std::path::Path) {
        match jkp::load_jkp_or_db(path) {
            Ok(rep) => {
                let mut added = 0;
                for prof in &rep.profiles {
                    if prof.save_to_disk().is_ok() {
                        added += 1;
                    }
                }
                if let Some(first) = rep.profiles.first() {
                    self.profile = first.clone();
                    self.time_pm = self.profile.hour >= 12;
                    self.recompute();
                }
                if added > 0 {
                    self.saved_profiles = BirthProfile::list_saved();
                }
                self.db_status = format!(
                    "{} — {} (saved {} profiles; loaded '{}' into chart)",
                    rep.format_detected, rep.notes, added, self.profile.name
                );
                self.status_msg = format!("Imported {} profile(s) from {}", added, path.display());
            }
            Err(e) => self.db_status = format!("Error: {e}"),
        }
    }

    fn step_transits(&mut self) {
        let step = match self.t_unit {
            TransitUnit::Minutes => Duration::minutes(self.t_factor),
            TransitUnit::Hour => Duration::hours(self.t_factor),
            TransitUnit::Days => Duration::days(self.t_factor),
            TransitUnit::Months => Duration::days(self.t_factor * 30),
            TransitUnit::Years => Duration::days(self.t_factor * 365),
        };
        self.t_dt += step;
    }

    fn draw_menu_bar(&mut self, ctx: &egui::Context) {
        let lang = self.cfg.language;
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button(i18n::tr(lang, "File", "फ़ाइल", "ফাইল"), |ui| {
                    if ui.button(i18n::tr(lang, "Entry Screen...", "प्रवेश स्क्रीन...", "এন্ট্রি স্ক্রিন...")).clicked() {
                        self.screen = AppScreen::Entry;
                        ui.close_menu();
                    }
                    if ui.button(i18n::tr(lang, "Save Profile", "प्रोफ़ाइल सहेजें", "প্রোফাইল সংরক্ষণ")).clicked() {
                        if let Ok(p) = self.profile.save_to_disk() {
                            self.saved_profiles = BirthProfile::list_saved();
                            self.status_msg = format!("Saved {}", p.display());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Database Manager (.jkp / .mdb)...").clicked() {
                        self.discovered_dbs = jkp::discover_local_databases();
                        self.show_db_manager = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export PDF (.pdf)").clicked() {
                        self.export_pdf_action();
                        ui.close_menu();
                    }
                    if ui.button("Export HTML / SVG (.html)").clicked() {
                        self.export_html_action();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(i18n::tr(lang, "Exit", "बाहर निकलें", "বন্ধ করুন")).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button(i18n::tr(lang, "Navigate", "नेविगेट", "নেভিগেট"), |ui| {
                    if ui.button("<- Back").clicked() {
                        self.go_back();
                        ui.close_menu();
                    }
                    if ui.button("-> Forward").clicked() {
                        self.go_forward();
                        ui.close_menu();
                    }
                    ui.separator();
                    ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for &t in Topic::RIBBON {
                            if ui.selectable_label(self.topic == t, t.full_label(lang)).clicked() {
                                self.screen = AppScreen::Viewer;
                                self.navigate_to(t);
                                ui.close_menu();
                            }
                        }
                    });
                });
                ui.menu_button(i18n::tr(lang, "Design", "डिज़ाइन", "ডিজাইন"), |ui| {
                    if ui.button("Page Designer...").clicked() {
                        self.show_page_designer = true;
                        ui.close_menu();
                    }
                    if ui.button("Kundli Designer...").clicked() {
                        self.show_kundli_designer = true;
                        ui.close_menu();
                    }
                    if ui.button("Options (City / Ayanamsha / Branding)...").clicked() {
                        self.show_options = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    for l in Language::ALL {
                        if ui.selectable_value(&mut self.cfg.language, l, l.label()).clicked() {
                            self.status_msg = format!("Language: {}", l.label());
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button(i18n::tr(lang, "View", "दृश्य", "ভিউ"), |ui| {
                    ui.checkbox(&mut self.cfg.show_ribbon, "Show Topic Ribbon");
                    ui.checkbox(&mut self.cfg.show_status_bar, "Show Status Bar");
                    ui.checkbox(&mut self.cfg.theme.show_degrees, "Show Degrees in Kundli");
                    ui.checkbox(&mut self.cfg.theme.dark_mode, "Dark UI Theme");
                });
                ui.menu_button(i18n::tr(lang, "Help", "सहायता", "সাহায্য"), |ui| {
                    if ui.button("About Astro Explorer").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for l in [Language::Bengali, Language::Hindi, Language::English] {
                        let lbl = match l {
                            Language::English => "EN",
                            Language::Hindi => "हिन्दी",
                            Language::Bengali => "বাংলা",
                        };
                        let active = self.cfg.language == l;
                        let txt = RichText::new(lbl).color(if active { Color32::WHITE } else { ui.visuals().text_color() }).strong();
                        if ui.selectable_label(active, txt).clicked() {
                            self.cfg.language = l;
                        }
                    }
                });
            });
        });
    }

    fn draw_entry_screen(&mut self, ctx: &egui::Context) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(if dark { Color32::from_rgb(20, 13, 9) } else { CHROME_BG }).inner_margin(Margin::same(16.0)))
            .show(ctx, |ui| {
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let avail_w = ui.available_width();
                    let panel_w = avail_w.min(920.0).max(320.0);
                    let pad_x = ((avail_w - panel_w) * 0.5).max(0.0);
                    let mut changed = false;

                    ui.horizontal(|ui| {
                        ui.add_space(pad_x);
                        ui.vertical(|ui| {
                            ui.set_width(panel_w);

                            // Classic Windows-pro styled Navy Title Bar matching Horoscope Explorer Entry Screen
                            egui::Frame::none()
                                .fill(NAVY)
                                .stroke(Stroke::new(1.0_f32, GOLD))
                                .rounding(Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 })
                                .inner_margin(Margin::symmetric(16.0, 10.0))
                                .show(ui, |ui| {
                                    ui.set_width(panel_w - 32.0);
                                    ui.horizontal(|ui| {
                                        draw_brand_emblem(ui, Some(&self.logo_tex), 46.0);
                                        ui.add_space(8.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(i18n::tr(
                                                    lang,
                                                    "Astro Explorer — Horoscope Entry Screen",
                                                    "एस्ट्रो एक्सप्लोरर — प्रवेश स्क्रीन",
                                                    "অ্যাস্ট্রো এক্সপ্লোরার — এন্ট্রি স্ক্রিন",
                                                ))
                                                .font(FontId::new(21.6, display_family()))
                                                .color(Color32::WHITE),
                                            );
                                            ui.label(
                                                RichText::new(i18n::tr(
                                                    lang,
                                                    "Offline Vedic Astrology • Kundali • Dashas • Matchmaking • Varshaphala • PDF & .JKP",
                                                    "ऑफ़लाइन वैदिक ज्योतिष • कुण्डली • दशा • विवाह मिलान • वर्षफल • PDF एवं .JKP",
                                                    "অফলাইন বৈদিক জ্যোতিষ • কোষ্ঠী • দশা • বিবাহ মিলন • বর্ষফল • PDF ও .JKP",
                                                ))
                                                .size(13.2)
                                                .color(Color32::from_rgb(232, 206, 132)),
                                            );
                                        });
                                        let gap = (ui.available_width() - 122.0).max(6.0);
                                        ui.add_space(gap);
                                        badge(ui, "100% OFFLINE", Color32::from_rgb(31, 18, 9), GOLD);
                                    });
                                });

                            // Main outer dialog body directly matching horologin.gif!
                            egui::Frame::none()
                                .fill(if dark { Color32::from_rgb(36, 24, 15) } else { Color32::from_rgb(240, 228, 200) })
                                .stroke(Stroke::new(1.2_f32, if dark { Color32::from_rgb(138, 90, 40) } else { Color32::from_rgb(162, 128, 78) }))
                                .rounding(Rounding { nw: 0.0, ne: 0.0, sw: 6.0, se: 6.0 })
                                .inner_margin(Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.set_width(panel_w - 28.0);
                                    let inner_w = panel_w - 28.0;
                                    let stacked = inner_w < 730.0;
                                    let right_w = if stacked { inner_w } else { 196.0 };
                                    let left_w = if stacked { inner_w } else { (inner_w - right_w - 14.0).max(460.0) };

                                    let draw_left = |app: &mut AstroExplorerApp, ui: &mut Ui, changed: &mut bool| {
                                        ui.set_width(left_w);
                                        card_frame(dark).show(ui, |ui| {
                                            ui.set_width(left_w - 24.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(i18n::tr(lang, "Horoscope", "जन्म कुण्डली", "জন্মকোষ্ঠী"))
                                                        .size(17.4)
                                                        .strong()
                                                        .color(if dark { Color32::from_rgb(240, 210, 140) } else { NAVY }),
                                                );
                                                ui.add_space(12.0);
                                                egui::ComboBox::from_id_salt("load_prof_cb")
                                                    .width(220.0)
                                                    .selected_text(format!(
                                                        "{} ({})",
                                                        i18n::tr(lang, "Saved Profiles", "सहेजे गए", "সংরক্ষিত"),
                                                        app.saved_profiles.len()
                                                    ))
                                                    .show_ui(ui, |ui| {
                                                        if app.saved_profiles.is_empty() {
                                                            ui.label(RichText::new("(No saved profiles yet)").small().weak());
                                                        } else {
                                                            ui.horizontal(|ui| {
                                                                ui.label("Search:");
                                                                ui.add(egui::TextEdit::singleline(&mut app.profile_search).desired_width(135.0));
                                                            });
                                                            ui.separator();
                                                            let q = app.profile_search.trim().to_ascii_lowercase();
                                                            let mut shown = 0usize;
                                                            ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                                                for (name, path) in app.saved_profiles.clone() {
                                                                    if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                                                                        continue;
                                                                    }
                                                                    if ui.button(&name).clicked() {
                                                                        if let Ok(prof) = BirthProfile::load_from_path(&path) {
                                                                            app.profile = prof;
                                                                            app.time_pm = app.profile.hour >= 12;
                                                                            *changed = true;
                                                                        }
                                                                    }
                                                                    shown += 1;
                                                                    if shown >= 80 {
                                                                        break;
                                                                    }
                                                                }
                                                                if shown == 0 {
                                                                    ui.label(RichText::new("No matching profiles.").small().weak());
                                                                } else if shown >= 80 && app.saved_profiles.len() > 80 {
                                                                    ui.label(RichText::new("Type above to filter remaining profiles...").small().weak());
                                                                }
                                                            });
                                                        }
                                                    });
                                            });
                                            ui.separator();
                                            ui.add_space(4.0);

                                            egui::Grid::new("entry_form_grid")
                                                .num_columns(2)
                                                .spacing([14.0, 10.0])
                                                .show(ui, |ui| {
                                                    // Name (classic pale-yellow highlight just like horologin.gif!)
                                                    ui.label(RichText::new(i18n::tr(lang, "Name:", "नाम:", "নাম:")).strong());
                                                    ui.horizontal_wrapped(|ui| {
                                                        let name_bg = if dark { Color32::from_rgb(54, 38, 22) } else { Color32::from_rgb(255, 252, 212) };
                                                        egui::Frame::none()
                                                            .fill(name_bg)
                                                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 124, 68)))
                                                            .inner_margin(Margin::symmetric(4.0, 2.0))
                                                            .show(ui, |ui| {
                                                                *changed |= ui.add(
                                                                    egui::TextEdit::singleline(&mut app.profile.name)
                                                                        .frame(false)
                                                                        .desired_width(210.0),
                                                                ).changed();
                                                            });
                                                        ui.add_space(6.0);
                                                        if ui.radio(app.profile.gender == "Male", i18n::tr(lang, "Male", "पुरुष", "পুরুষ")).clicked() {
                                                            app.profile.gender = "Male".into();
                                                        }
                                                        if ui.radio(app.profile.gender == "Female", i18n::tr(lang, "Female", "स्त्री", "মহিলা")).clicked() {
                                                            app.profile.gender = "Female".into();
                                                        }
                                                    });
                                                    ui.end_row();

                                                    // Birth Date + Cast for Now
                                                    ui.label(RichText::new(i18n::tr(lang, "Birth Date:", "जन्म तिथि:", "জন্ম তারিখ:")).strong());
                                                    ui.horizontal_wrapped(|ui| {
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.day).range(1..=31).prefix("D ")).changed();
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.month).range(1..=12).prefix("M ")).changed();
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.year).range(1800..=2200).prefix("Y ")).changed();
                                                        ui.add_space(8.0);
                                                        if ui.button(i18n::tr(lang, "Cast for Now", "वर्तमान समय", "বর্তমান সময়")).clicked() {
                                                            let now = Local::now();
                                                            app.profile.year = now.year();
                                                            app.profile.month = now.month();
                                                            app.profile.day = now.day();
                                                            app.profile.hour = now.hour();
                                                            app.profile.minute = now.minute();
                                                            app.profile.second = now.second();
                                                            app.time_pm = app.profile.hour >= 12;
                                                            *changed = true;
                                                        }
                                                    });
                                                    ui.end_row();

                                                    // Birth Time + AM / PM
                                                    ui.label(RichText::new(i18n::tr(lang, "Birth Time:", "जन्म समय:", "জন্ম সময়:")).strong());
                                                    let mut h12 = if app.profile.hour == 0 {
                                                        12
                                                    } else if app.profile.hour > 12 {
                                                        app.profile.hour - 12
                                                    } else {
                                                        app.profile.hour
                                                    };
                                                    ui.horizontal_wrapped(|ui| {
                                                        if ui.add(egui::DragValue::new(&mut h12).range(1..=12).prefix("H ")).changed() {
                                                            app.profile.hour = if app.time_pm { (h12 % 12) + 12 } else { h12 % 12 };
                                                            *changed = true;
                                                        }
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.minute).range(0..=59).prefix("M ")).changed();
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.second).range(0..=59).prefix("S ")).changed();
                                                        ui.add_space(8.0);
                                                        if ui.radio(!app.time_pm, "AM").clicked() {
                                                            app.time_pm = false;
                                                            app.profile.hour %= 12;
                                                            *changed = true;
                                                        }
                                                        if ui.radio(app.time_pm, "PM").clicked() {
                                                            app.time_pm = true;
                                                            app.profile.hour = (app.profile.hour % 12) + 12;
                                                            *changed = true;
                                                        }
                                                    });
                                                    ui.end_row();

                                                    // Place + Longitude + Latitude
                                                    ui.label(RichText::new(i18n::tr(lang, "Place:", "स्थान:", "স্থান:")).strong());
                                                    ui.horizontal_wrapped(|ui| {
                                                        egui::Frame::none()
                                                            .fill(if dark { Color32::from_rgb(44, 30, 18) } else { Color32::WHITE })
                                                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 124, 68)))
                                                            .inner_margin(Margin::symmetric(4.0, 2.0))
                                                            .show(ui, |ui| {
                                                                *changed |= ui.add(egui::TextEdit::singleline(&mut app.profile.place).frame(false).desired_width(175.0)).changed();
                                                            });
                                                        ui.label("Lon:");
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.longitude).speed(0.05).range(-180.0..=180.0).suffix("°")).changed();
                                                        ui.label("Lat:");
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.latitude).speed(0.05).range(-90.0..=90.0).suffix("°")).changed();
                                                    });
                                                    ui.end_row();

                                                    // Country + GMT Difference + City Atlas
                                                    ui.label(RichText::new(i18n::tr(lang, "Country:", "देश:", "দেশ:")).strong());
                                                    ui.horizontal_wrapped(|ui| {
                                                        egui::Frame::none()
                                                            .fill(if dark { Color32::from_rgb(44, 30, 18) } else { Color32::WHITE })
                                                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 124, 68)))
                                                            .inner_margin(Margin::symmetric(4.0, 2.0))
                                                            .show(ui, |ui| {
                                                                *changed |= ui.add(egui::TextEdit::singleline(&mut app.profile.country).frame(false).desired_width(175.0)).changed();
                                                            });
                                                        ui.label("GMT:");
                                                        *changed |= ui.add(egui::DragValue::new(&mut app.profile.tz_offset_hours).speed(0.25).range(-12.0..=14.0).suffix("h")).changed();
                                                        ui.add_space(6.0);
                                                        if ui.button(i18n::tr(lang, "City Atlas...", "शहर सूची...", "শহর তালিকা...")).clicked() {
                                                            app.show_options = true;
                                                            app.options_tab = OptionsTab::City;
                                                        }
                                                    });
                                                    ui.end_row();
                                                });

                                            ui.add_space(16.0);
                                            ui.separator();
                                            ui.add_space(10.0);

                                            // Classic 6-button vector icon toolbar matching button.gif (fits 1 row even at 820px!)
                                            let tile_w = ((ui.available_width() - 48.0) / 6.0).clamp(54.0, 88.0);
                                            let tool_tile = |ui: &mut Ui, kind: u8, label: &str| -> bool {
                                                let sz = Vec2::new(tile_w, 54.0);
                                                let (rect, resp) = ui.allocate_exact_size(sz, Sense::click());
                                                let hovered = resp.hovered();
                                                let bg = if hovered {
                                                    if dark { Color32::from_rgb(84, 52, 24) } else { Color32::from_rgb(252, 224, 152) }
                                                } else if dark {
                                                    Color32::from_rgb(46, 31, 18)
                                                } else {
                                                    Color32::from_rgb(248, 240, 218)
                                                };
                                                let bcol = if hovered { RIBBON_ACTIVE } else { Color32::from_rgb(184, 140, 82) };
                                                let p = ui.painter_at(rect);
                                                p.rect_filled(rect, Rounding::same(4.0), bg);
                                                p.rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0_f32, bcol));
                                                let cx = rect.center().x;
                                                let iy = rect.min.y + 18.0;
                                                match kind {
                                                    0 => {
                                                        // Floppy Save icon (rich brown & gold)
                                                        let r = egui::Rect::from_center_size(Pos2::new(cx, iy), Vec2::splat(20.0));
                                                        p.rect_filled(r, Rounding::same(2.0), Color32::from_rgb(104, 56, 22));
                                                        p.rect_filled(egui::Rect::from_min_size(Pos2::new(cx - 6.0, iy - 10.0), Vec2::new(12.0, 7.0)), 0.0, GOLD);
                                                        p.rect_filled(egui::Rect::from_min_size(Pos2::new(cx - 5.0, iy + 1.0), Vec2::new(10.0, 7.0)), 1.0, Color32::from_rgb(254, 245, 214));
                                                    }
                                                    1 => {
                                                        // Delete bin icon (slate/red X)
                                                        let r = egui::Rect::from_center_size(Pos2::new(cx, iy + 1.0), Vec2::new(16.0, 18.0));
                                                        p.rect_stroke(r, Rounding::same(2.0), Stroke::new(1.6_f32, Color32::from_rgb(120, 120, 130)));
                                                        p.line_segment([Pos2::new(cx - 10.0, iy - 8.0), Pos2::new(cx + 10.0, iy - 8.0)], Stroke::new(2.0_f32, Color32::from_rgb(176, 48, 48)));
                                                        p.line_segment([Pos2::new(cx - 3.0, iy - 4.0), Pos2::new(cx - 3.0, iy + 6.0)], Stroke::new(1.1_f32, Color32::from_rgb(120, 120, 130)));
                                                        p.line_segment([Pos2::new(cx + 3.0, iy - 4.0), Pos2::new(cx + 3.0, iy + 6.0)], Stroke::new(1.1_f32, Color32::from_rgb(120, 120, 130)));
                                                    }
                                                    2 => {
                                                        // PDF document icon (red)
                                                        let r = egui::Rect::from_center_size(Pos2::new(cx, iy), Vec2::new(18.0, 21.0));
                                                        p.rect_filled(r, Rounding::same(2.0), Color32::WHITE);
                                                        p.rect_stroke(r, Rounding::same(2.0), Stroke::new(1.4_f32, Color32::from_rgb(186, 36, 36)));
                                                        p.rect_filled(egui::Rect::from_min_size(Pos2::new(cx - 9.0, iy - 3.0), Vec2::new(18.0, 9.0)), 1.0, Color32::from_rgb(186, 36, 36));
                                                        p.text(Pos2::new(cx, iy + 1.5), Align2::CENTER_CENTER, "PDF", FontId::proportional(7.5), Color32::WHITE);
                                                    }
                                                    3 => {
                                                        // HTML document icon (burnt orange)
                                                        let r = egui::Rect::from_center_size(Pos2::new(cx, iy), Vec2::new(18.0, 21.0));
                                                        p.rect_filled(r, Rounding::same(2.0), Color32::from_rgb(255, 248, 230));
                                                        p.rect_stroke(r, Rounding::same(2.0), Stroke::new(1.4_f32, Color32::from_rgb(217, 107, 24)));
                                                        p.rect_filled(egui::Rect::from_min_size(Pos2::new(cx - 9.0, iy - 3.0), Vec2::new(18.0, 9.0)), 1.0, Color32::from_rgb(217, 107, 24));
                                                        p.text(Pos2::new(cx, iy + 1.5), Align2::CENTER_CENTER, "HTM", FontId::proportional(7.0), Color32::WHITE);
                                                    }
                                                    4 => {
                                                        // Save .JKP DB box icon (amber/gold)
                                                        let r = egui::Rect::from_center_size(Pos2::new(cx, iy + 1.0), Vec2::new(22.0, 17.0));
                                                        p.rect_filled(r, Rounding::same(2.0), Color32::from_rgb(218, 165, 32));
                                                        p.rect_stroke(r, Rounding::same(2.0), Stroke::new(1.2_f32, Color32::from_rgb(138, 92, 12)));
                                                        p.rect_filled(egui::Rect::from_min_size(Pos2::new(cx - 8.0, iy - 8.0), Vec2::new(16.0, 7.0)), 1.0, Color32::from_rgb(252, 238, 194));
                                                        p.text(Pos2::new(cx, iy + 2.0), Align2::CENTER_CENTER, "DB", FontId::proportional(8.0), Color32::WHITE);
                                                    }
                                                    _ => {
                                                        // Open .JKP folder icon (dark espresso & gold)
                                                        let tab = egui::Rect::from_min_size(Pos2::new(cx - 10.0, iy - 8.0), Vec2::new(9.0, 4.0));
                                                        let r = egui::Rect::from_min_size(Pos2::new(cx - 11.0, iy - 5.0), Vec2::new(22.0, 15.0));
                                                        p.rect_filled(tab, 1.0, Color32::from_rgb(138, 72, 18));
                                                        p.rect_filled(r, Rounding::same(2.0), Color32::from_rgb(56, 32, 16));
                                                        p.rect_stroke(r, Rounding::same(2.0), Stroke::new(1.2_f32, GOLD));
                                                        p.text(Pos2::new(cx, iy + 2.5), Align2::CENTER_CENTER, "JKP", FontId::proportional(7.5), GOLD);
                                                    }
                                                }
                                                p.text(
                                                    Pos2::new(cx, rect.max.y - 12.0),
                                                    Align2::CENTER_CENTER,
                                                    label,
                                                    FontId::proportional(13.2),
                                                    ui.visuals().text_color(),
                                                );
                                                resp.clicked()
                                            };
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(7.0, 6.0);
                                                if tool_tile(ui, 0, i18n::tr(lang, "Save", "सहेजें", "সেভ")) {
                                                    match app.profile.save_to_disk() {
                                                        Ok(p) => {
                                                            app.saved_profiles = BirthProfile::list_saved();
                                                            app.status_msg = format!("Saved {}", p.display());
                                                        }
                                                        Err(e) => app.status_msg = e,
                                                    }
                                                }
                                                if tool_tile(ui, 1, i18n::tr(lang, "Delete", "हटाएँ", "মুছুন")) {
                                                    let _ = BirthProfile::delete_from_disk(&app.profile.name);
                                                    app.saved_profiles = BirthProfile::list_saved();
                                                    app.status_msg = format!("Deleted {}", app.profile.name);
                                                }
                                                if tool_tile(ui, 2, i18n::tr(lang, "Save PDF", "PDF सहेजें", "PDF সেভ")) {
                                                    app.export_pdf_action();
                                                }
                                                if tool_tile(ui, 3, i18n::tr(lang, "Save HTML", "HTML सहेजें", "HTML সেভ")) {
                                                    app.export_html_action();
                                                }
                                                if tool_tile(ui, 4, i18n::tr(lang, "Save .JKP", "DB सहेजें", "DB সেভ")) {
                                                    app.export_jkp_action();
                                                }
                                                if tool_tile(ui, 5, i18n::tr(lang, "Open .JKP", "DB खोलें", "DB খুলুন")) {
                                                    app.discovered_dbs = jkp::discover_local_databases();
                                                    app.show_db_manager = true;
                                                }
                                            });
                                            ui.add_space(10.0);
                                            // Astrologer Watermark & Photo Portion
                                            let mut open_photo_pick = false;
                                            let mut open_details_opts = false;
                                            egui::Frame::none()
                                                .fill(if dark { Color32::from_rgb(38, 28, 18) } else { Color32::from_rgb(252, 240, 200) })
                                                .stroke(Stroke::new(1.0_f32, RIBBON_ACTIVE))
                                                .rounding(Rounding::same(4.0))
                                                .inner_margin(Margin::same(8.0))
                                                .show(ui, |ui| {
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.checkbox(&mut app.cfg.report.watermark_enabled, RichText::new("Watermark").font(FontId::new(13.5, semibold_family())).color(if dark { GOLD } else { NAVY }));
                                                        if let Some(ref tex) = app.astro_photo_tex {
                                                            ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))).rounding(Rounding::same(12.0)));
                                                        }
                                                        ui.label(RichText::new("Name:").small().strong());
                                                        ui.add(egui::TextEdit::singleline(&mut app.cfg.report.watermark_name).desired_width(98.0));
                                                        ui.label(RichText::new("Ph:").small().strong());
                                                        ui.add(egui::TextEdit::singleline(&mut app.cfg.report.watermark_phone).desired_width(96.0));
                                                        ui.label(RichText::new("Address:").small().strong());
                                                        ui.add(egui::TextEdit::singleline(&mut app.cfg.report.watermark_address).desired_width(98.0));
                                                        if ui.button(if app.astro_photo_tex.is_some() { "Change Photo" } else { "Photo..." }).clicked() {
                                                            open_photo_pick = true;
                                                        }
                                                        if ui.button("More...").clicked() {
                                                            open_details_opts = true;
                                                        }
                                                    });
                                                });
                                            if open_photo_pick {
                                                app.pick_astro_photo_action(ui.ctx());
                                            }
                                            if open_details_opts {
                                                app.show_options = true;
                                                app.options_tab = OptionsTab::YourDetails;
                                            }
                                            ui.add_space(4.0);
                                        });
                                    };

                                    let draw_right = |app: &mut AstroExplorerApp, ui: &mut Ui| {
                                        ui.set_width(right_w);
                                        // Language dropdown matching langu.gif!
                                        card_frame(dark).show(ui, |ui| {
                                            ui.set_width(right_w - 24.0);
                                            ui.label(RichText::new(i18n::tr(lang, "Language", "भाषा", "ভাষা")).strong().color(if dark { Color32::WHITE } else { NAVY }));
                                            ui.add_space(3.0);
                                            egui::ComboBox::from_id_salt("entry_lang_cb")
                                                .width(right_w - 36.0)
                                                .selected_text(app.cfg.language.label())
                                                .show_ui(ui, |ui| {
                                                    for l in Language::ALL {
                                                        ui.selectable_value(&mut app.cfg.language, l, l.label());
                                                    }
                                                });
                                        });
                                        ui.add_space(8.0);
                                        // Mode buttons matching horologin.gif!
                                        card_frame(dark).show(ui, |ui| {
                                            ui.set_width(right_w - 24.0);
                                            ui.label(RichText::new(i18n::tr(lang, "Mode", "मोड", "মোড")).strong().color(if dark { Color32::WHITE } else { NAVY }));
                                            ui.add_space(4.0);
                                            for (m, lbl) in [
                                                (AppMode::Horoscope, i18n::tr(lang, "Horoscope", "कुण्डली", "কোষ্ঠী")),
                                                (AppMode::Marriage, i18n::tr(lang, "Marriage", "विवाह मिलान", "বিবাহ মিলন")),
                                                (AppMode::Varshaphala, i18n::tr(lang, "Varshaphala", "वर्षफल", "বর্ষফল")),
                                            ] {
                                                let active = app.mode == m;
                                                let btn = egui::Button::new(
                                                    RichText::new(lbl).color(if active { Color32::WHITE } else { ui.visuals().text_color() }).strong(),
                                                )
                                                .fill(if active { RIBBON_ACTIVE } else { if dark { Color32::from_rgb(52, 34, 20) } else { Color32::from_rgb(242, 228, 198) } })
                                                .stroke(Stroke::new(if active { 1.4_f32 } else { 0.8_f32 }, if active { GOLD } else { Color32::from_rgb(156, 114, 62) }))
                                                .min_size(Vec2::new(right_w - 36.0, 30.0));
                                                if ui.add(btn).clicked() {
                                                    app.mode = m;
                                                }
                                            }
                                        });
                                        ui.add_space(8.0);
                                        // Bottom brand card matching PublicSoft slot in warm golden-cream & brown!
                                        egui::Frame::none()
                                            .fill(if dark { Color32::from_rgb(42, 28, 16) } else { Color32::from_rgb(248, 224, 152) })
                                            .stroke(Stroke::new(1.2_f32, if dark { GOLD } else { NAVY }))
                                            .rounding(Rounding::same(4.0))
                                            .inner_margin(Margin::same(10.0))
                                            .show(ui, |ui| {
                                                ui.set_width(right_w - 20.0);
                                                ui.vertical_centered(|ui| {
                                                    draw_brand_emblem(ui, Some(&app.logo_tex), 48.0);
                                                    ui.label(RichText::new("Astro Explorer").strong().color(if dark { Color32::WHITE } else { NAVY }));
                                                    ui.label(RichText::new(format!("{} • {}", sign_name(app.chart.lagna_sign, lang), sign_name(app.chart.planets[1].sign, lang))).small());
                                                });
                                            });
                                    };

                                    if stacked {
                                        draw_left(self, ui, &mut changed);
                                        ui.add_space(10.0);
                                        draw_right(self, ui);
                                    } else {
                                        ui.horizontal_top(|ui| {
                                            ui.vertical(|ui| {
                                                draw_left(self, ui, &mut changed);
                                            });
                                            ui.add_space(12.0);
                                            ui.vertical(|ui| {
                                                draw_right(self, ui);
                                            });
                                        });
                                    }

                                    // Bottom Generate / Options bar matching horologin.gif!
                                    ui.add_space(12.0);
                                    ui.separator();
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let gen_btn = egui::Button::new(
                                            RichText::new(i18n::tr(lang, "  Generate  ", "  कुण्डली बनाएँ  ", "  তৈরি করুন  "))
                                                .strong()
                                                .size(17.4)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(NAVY)
                                        .stroke(Stroke::new(1.2_f32, GOLD))
                                        .min_size(Vec2::new(145.0, 34.0));
                                        if ui.add(gen_btn).clicked() {
                                            self.recompute();
                                            self.screen = AppScreen::Viewer;
                                            let dest = match self.mode {
                                                AppMode::Horoscope => Topic::Lagna,
                                                AppMode::Marriage => Topic::Marriage,
                                                AppMode::Varshaphala => Topic::Varshaphal,
                                            };
                                            self.navigate_to(dest);
                                        }
                                        ui.add_space(10.0);
                                        ui.label(
                                            RichText::new(i18n::tr(
                                                lang,
                                                "Select Language & Mode, then press Generate.",
                                                "भाषा व मोड चुनकर 'कुण्डली बनाएँ' दबाएँ।",
                                                "ভাষা ও মোড নির্বাচন করে 'তৈরি করুন' ক্লিক করুন।",
                                            ))
                                            .small()
                                            .color(if dark { Color32::from_rgb(232, 204, 148) } else { NAVY }),
                                        );
                                        ui.add_space(14.0);
                                        if ui.add_sized([110.0, 30.0], egui::Button::new(i18n::tr(lang, "Options", "विकल्प", "অপশন"))).clicked() {
                                            self.show_options = true;
                                        }
                                        if ui.add_sized([122.0, 30.0], egui::Button::new(i18n::tr(lang, "Page Designer", "पृष्ठ डिज़ाइन", "পেজ ডিজাইন"))).clicked() {
                                            self.show_page_designer = true;
                                        }
                                        if ui.add_sized([122.0, 30.0], egui::Button::new(i18n::tr(lang, "Kundli Designer", "कुण्डली डिज़ाइन", "কোষ্ঠী ডিজাইন"))).clicked() {
                                            self.show_kundli_designer = true;
                                        }
                                    });
                                });
                        });
                    });

                    if changed {
                        self.recompute();
                    }
                });
            });
    }

    fn draw_viewer_header(&mut self, ctx: &egui::Context) {
        let lang = self.cfg.language;
        egui::TopBottomPanel::top("viewer_nav_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(i18n::tr(lang, "Entry", "मुख्य", "এন্ট্রি")).clicked() {
                    self.screen = AppScreen::Entry;
                }
                if ui.button("Page Designer").clicked() {
                    self.show_page_designer = true;
                }
                if ui.button("Kundli").clicked() {
                    self.show_kundli_designer = true;
                }
                if ui.button(".JKP DB").clicked() {
                    self.discovered_dbs = jkp::discover_local_databases();
                    self.show_db_manager = true;
                }
                if ui.button("PDF").clicked() {
                    self.export_pdf_action();
                }
                ui.separator();
                if ui.add_enabled(self.hist_idx > 0, egui::Button::new("<-")).clicked() {
                    self.go_back();
                }
                if ui.add_enabled(self.hist_idx + 1 < self.history.len(), egui::Button::new("->")).clicked() {
                    self.go_forward();
                }
                let mut picked = self.topic;
                let cb_w = (ui.available_width() * 0.42).clamp(160.0, 270.0);
                egui::ComboBox::from_id_salt("topic_combo")
                    .width(cb_w)
                    .selected_text(self.topic.full_label(lang))
                    .show_ui(ui, |ui| {
                        for &t in Topic::RIBBON {
                            ui.selectable_value(&mut picked, t, t.full_label(lang));
                        }
                    });
                if picked != self.topic {
                    self.navigate_to(picked);
                }

                let rem = ui.available_width();
                if rem > 110.0 {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(rem, 24.0), Sense::hover());
                    ui.painter().rect_filled(rect, 3.0, NAVY);
                    ui.painter().text(
                        Pos2::new(rect.min.x + 8.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        format!("{}  ({:04}-{:02}-{:02})", self.profile.name, self.profile.year, self.profile.month, self.profile.day),
                        FontId::proportional(15.0),
                        Color32::WHITE,
                    );
                }
            });
        });

        if self.cfg.show_ribbon {
            egui::TopBottomPanel::top("topic_ribbon")
                .frame(egui::Frame::none().fill(RIBBON_BG).inner_margin(Margin::symmetric(6.0, 5.0)))
                .show(ctx, |ui| {
                    ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for &t in Topic::RIBBON {
                                let selected = self.topic == t;
                                let bg = if selected { RIBBON_ACTIVE } else { RIBBON_BTN };
                                let border = if selected { GOLD } else { Color32::from_rgb(138, 92, 48) };
                                let btn = egui::Button::new(
                                    RichText::new(t.short_label(lang))
                                        .size(13.8)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(bg)
                                .stroke(Stroke::new(if selected { 1.6_f32 } else { 0.7_f32 }, border))
                                .rounding(Rounding::same(3.0))
                                .min_size(Vec2::new(66.0, 30.0));
                                if ui.add(btn).clicked() {
                                    self.navigate_to(t);
                                }
                            }
                        });
                    });
                });
        }
    }

    fn draw_status_bar(&mut self, ctx: &egui::Context) {
        if !self.cfg.show_status_bar {
            return;
        }
        let lang = self.cfg.language;
        egui::TopBottomPanel::bottom("bottom_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                let m = &self.chart.planets[Planet::Moon.index()];
                ui.label(RichText::new(format!("{}: {}", i18n::tr(lang, "Lagna", "लग्न", "লগ্ন"), sign_name(self.chart.lagna_sign, lang))).small().strong());
                ui.separator();
                ui.label(RichText::new(format!("{}: {} ({})", i18n::tr(lang, "Moon", "चन्द्र", "চন্দ্র"), sign_name(m.sign, lang), i18n::nakshatra_name(m.nakshatra_idx, lang))).small());
                ui.separator();
                ui.label(RichText::new(format!("{} {}", self.cfg.ayanamsha.label(), format_dms(self.chart.ayanamsha))).small());
                ui.separator();
                ui.label(RichText::new(&self.status_msg).small().weak());
            });
        });
    }

    fn view_topic(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        ui.horizontal_wrapped(|ui| {
            let hc = self.cfg.theme.heading_col;
            let lum = (hc[0] as u16 + hc[1] as u16 + hc[2] as u16) / 3;
            let hcol = if self.cfg.theme.dark_mode && lum < 100 { GOLD } else { c32(hc) };
            ui.label(
                RichText::new(self.topic.full_label(lang))
                    .font(FontId::new(22.0, display_family()))
                    .color(hcol),
            );
            ui.add_space(16.0);
            for cs in ChartStyle::ALL {
                if ui.selectable_label(self.cfg.chart_style == cs, cs.label()).clicked() {
                    self.cfg.chart_style = cs;
                }
            }
        });
        let (lr, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(200.0), 2.5), Sense::hover());
        ui.painter().rect_filled(lr, 0.0, GOLD);
        ui.add_space(10.0);

        match self.topic {
            Topic::Details => self.topic_details(ui),
            Topic::Lagna => self.topic_lagna(ui),
            Topic::Shodash1 => self.topic_shodash_group(ui, &[1, 2, 3, 4]),
            Topic::Shodash2 => self.topic_shodash_group(ui, &[7, 9, 10, 12]),
            Topic::Shodash3 => self.topic_shodash_group(ui, &[16, 20, 24, 27]),
            Topic::Shodash4 => self.topic_shodash_group(ui, &[30, 40, 45, 60]),
            Topic::Bhava => self.topic_bhava(ui),
            Topic::Upgraha => self.topic_upagraha(ui),
            Topic::BhinAsht1 => self.topic_bhin_asht(ui, &[0, 1, 2, 3]),
            Topic::BhinAsht2 => self.topic_bhin_asht(ui, &[4, 5, 6]),
            Topic::Ashtak => self.topic_sarva_ashtak(ui),
            Topic::Maitri => self.topic_maitri(ui),
            Topic::Sudarshan => {
                let sz = ui.available_width().min(440.0).max(240.0);
                ui.label(i18n::tr(lang, "Outer ring: Lagna  |  Middle ring: Moon  |  Inner ring: Sun", "बाहरी वलय: लग्न  |  मध्य वलय: चन्द्र  |  भीतरी वलय: सूर्य", "বাহিরের বলয়: লগ্ন  |  মধ্য বলয়: চন্দ্র  |  ভেতরের বলয়: সূর্য"));
                ui.add_space(8.0);
                draw_sudarshan_chakra(ui, &self.chart, &self.cfg, sz);
            }
            Topic::Karakas => self.topic_karakas(ui),
            Topic::Shani => self.topic_shani(ui),
            Topic::Shadbala => self.topic_shadbala(ui),
            Topic::Conjunct => self.topic_conjunctions(ui),
            Topic::Vimsot | Topic::Pratyantar => self.topic_vimshottari(ui, 1.0),
            Topic::Tribhagi => self.topic_vimshottari(ui, 80.0 / 120.0),
            Topic::Yogini => self.topic_yogini(ui),
            Topic::Predictions => self.topic_predictions(ui),
            Topic::KP => self.topic_kp(ui),
            Topic::Jaimini => self.topic_jaimini(ui),
            Topic::Transits => self.topic_transits(ui),
            Topic::Marriage => self.topic_marriage(ui),
            Topic::Varshaphal => self.topic_varshaphal(ui),
            Topic::Export => self.topic_export(ui),
        }
    }

    fn topic_details(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let th = &self.cfg.theme;
        egui::Frame::none()
            .fill(if th.dark_mode { Color32::from_rgb(30, 21, 14) } else { Color32::from_rgb(255, 251, 238) })
            .stroke(Stroke::new(2.0_f32, GOLD))
            .rounding(Rounding::same(6.0))
            .inner_margin(22.0)
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    draw_brand_emblem(ui, Some(&self.logo_tex), 68.0);
                    ui.add_space(6.0);
                    ui.label(RichText::new("ASTRO EXPLORER").font(FontId::new(27.0, display_family())).color(if th.dark_mode { Color32::from_rgb(240, 210, 140) } else { NAVY }));
                    ui.label(RichText::new(&self.cfg.report.report_title).font(FontId::new(20.0, semibold_family())).color(c32(th.heading_col)));
                    ui.add_space(6.0);
                    ui.label(RichText::new(&self.profile.name).font(FontId::new(26.0, display_family())).color(c32(th.per_name_col)));
                    ui.add_space(10.0);
                    let p = &self.chart.panchang;
                    egui::Grid::new("cover_grid").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                        ui.label(RichText::new(i18n::tr(lang, "Birth Date:", "जन्म तिथि:", "জন্ম তারিখ:")).strong());
                        ui.label(format!("{:04}-{:02}-{:02}", self.profile.year, self.profile.month, self.profile.day));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Birth Time:", "जन्म समय:", "জন্ম সময়:")).strong());
                        ui.label(format!("{:02}:{:02}:{:02} (GMT {:+.2})", self.profile.hour, self.profile.minute, self.profile.second, self.profile.tz_offset_hours));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Place:", "स्थान:", "স্থান:")).strong());
                        ui.label(format!("{}, {} ({:.4}, {:.4})", self.profile.place, self.profile.country, self.profile.latitude, self.profile.longitude));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Lagna:", "लग्न:", "লগ্ন:")).strong());
                        ui.label(format!("{} {}", sign_name(self.chart.lagna_sign, lang), format_dms(self.chart.lagna_deg_in_sign)));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Moon Sign:", "चन्द्र राशि:", "চন্দ্র রাশি:")).strong());
                        ui.label(sign_name(self.chart.planets[1].sign, lang));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Nakshatra:", "नक्षत्र:", "নক্ষত্র:")).strong());
                        ui.label(format!("{} ({})", i18n::nakshatra_name(self.chart.planets[1].nakshatra_idx, lang), self.chart.planets[1].pada));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Tithi / Vara:", "तिथि / वार:", "তিথি / বার:")).strong());
                        ui.label(format!("{} {} | {}", i18n::paksha_label(p.paksha, lang), i18n::tithi_label(p.tithi_name, lang), i18n::vara_label(p.vara, lang)));
                        ui.end_row();
                        ui.label(RichText::new(i18n::tr(lang, "Ayanamsha:", "अयनांश:", "অয়নাংশ:")).strong());
                        ui.label(format!("{} {}", self.cfg.ayanamsha.label(), format_dms(self.chart.ayanamsha)));
                        ui.end_row();
                    });
                    ui.add_space(16.0);
                    egui::Frame::none()
                        .fill(if th.dark_mode { Color32::from_rgb(40, 27, 17) } else { Color32::from_rgb(252, 242, 208) })
                        .stroke(Stroke::new(1.2_f32, GOLD))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(16.0, 10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if let Some(ref tex) = self.astro_photo_tex {
                                    ui.add(egui::Image::new((tex.id(), Vec2::splat(64.0))).rounding(Rounding::same(32.0)));
                                    ui.add_space(8.0);
                                }
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&self.cfg.report.display_name).font(FontId::new(17.5, display_family())).color(c32(th.company_name_col)));
                                    if !self.cfg.report.astrologer_title.trim().is_empty() {
                                        ui.label(RichText::new(self.cfg.report.astrologer_title.trim()).font(FontId::new(13.5, semibold_family())).color(c32(th.sub_head_col)));
                                    }
                                    let mut contact = Vec::new();
                                    if !self.cfg.report.display_phone.trim().is_empty() {
                                        contact.push(format!("Ph: {}", self.cfg.report.display_phone.trim()));
                                    }
                                    if !self.cfg.report.astrologer_email.trim().is_empty() {
                                        contact.push(self.cfg.report.astrologer_email.trim().to_string());
                                    }
                                    if !self.cfg.report.display_address.trim().is_empty() {
                                        contact.push(self.cfg.report.display_address.trim().to_string());
                                    }
                                    ui.label(RichText::new(contact.join("  |  ")).color(c32(th.company_address_col)));
                                });
                            });
                        });
                });
            });
    }

    fn topic_lagna(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        let sz = (ui.available_width() * 0.44).clamp(220.0, 320.0);
        let (d1_l, d1_p) = chart_to_varga_signs(&self.chart, 1);
        let (d9_l, d9_p) = chart_to_varga_signs(&self.chart, 9);
        ui.horizontal_wrapped(|ui| {
            if draw_kundali(ui, i18n::tr(lang, "D1 Lagna Kundli", "लग्न कुण्डली (D1)", "লগ্ন কোষ্ঠী (D1)"), d1_l, d1_p, &self.chart, &self.cfg, sz) {
                self.show_kundli_designer = true;
            }
            ui.add_space(14.0);
            if draw_kundali(ui, i18n::tr(lang, "D9 Navamsa", "नवांश कुण्डली (D9)", "নবাংশ কোষ্ঠী (D9)"), d9_l, d9_p, &self.chart, &self.cfg, sz) {
                self.show_kundli_designer = true;
            }
        });
        ui.add_space(12.0);
        card_frame(dark).show(ui, |ui| {
            egui::Grid::new("lagna_ptbl").striped(true).num_columns(8).spacing([14.0, 5.0]).show(ui, |ui| {
                for h in [
                    i18n::tr(lang, "Planet", "ग्रह", "গ্রহ"),
                    i18n::tr(lang, "Sign", "राशि", "রাশি"),
                    i18n::tr(lang, "Degree", "अंश", "ডিগ্রি"),
                    i18n::tr(lang, "House", "भाव", "ভাব"),
                    i18n::tr(lang, "Nakshatra", "नक्षत्र", "নক্ষত্র"),
                    i18n::tr(lang, "Pada", "चरण", "পাদ"),
                    i18n::tr(lang, "Lord", "स्वामी", "অধিপতি"),
                    i18n::tr(lang, "Dignity", "अवस्था", "অবস্থা"),
                ] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                ui.label(RichText::new(i18n::asc_short(lang)).strong());
                ui.label(sign_name(self.chart.lagna_sign, lang));
                ui.label(format_dms(self.chart.lagna_deg_in_sign));
                ui.label("1");
                ui.label(i18n::nakshatra_name(self.chart.lagna_nakshatra_idx, lang));
                ui.label(format!("{}", self.chart.lagna_pada));
                ui.label("-");
                badge(ui, "Asc", Color32::WHITE, NAVY);
                ui.end_row();
                for pp in &self.chart.planets {
                    ui.label(RichText::new(pp.planet.name(lang)).strong());
                    ui.label(sign_name(pp.sign, lang));
                    ui.label(format_dms(pp.deg_in_sign));
                    ui.label(format!("{}", pp.house));
                    ui.label(i18n::nakshatra_name(pp.nakshatra_idx, lang));
                    ui.label(format!("{}", pp.pada));
                    ui.label(pp.nakshatra_lord.name(lang));
                    ui.horizontal(|ui| {
                        let (bg, fg) = match pp.dignity {
                            "Exalted" | "Own Sign" => (Color32::from_rgb(28, 128, 62), Color32::WHITE),
                            "Debilitated" => (Color32::from_rgb(176, 40, 40), Color32::WHITE),
                            _ => (Color32::from_rgb(228, 224, 214), Color32::from_rgb(35, 35, 35)),
                        };
                        badge(ui, i18n::dignity_label(pp.dignity, lang), fg, bg);
                        if pp.retrograde && !matches!(pp.planet, Planet::Rahu | Planet::Ketu) {
                            badge(ui, "R", Color32::WHITE, Color32::from_rgb(176, 48, 48));
                        }
                        if pp.combust {
                            badge(ui, "C", Color32::WHITE, Color32::from_rgb(180, 108, 20));
                        }
                    });
                    ui.end_row();
                }
            });
        });
    }

    fn topic_shodash_group(&mut self, ui: &mut Ui, divs: &[u8]) {
        let lang = self.cfg.language;
        let sz = (ui.available_width() * 0.44).clamp(210.0, 290.0);
        ui.horizontal_wrapped(|ui| {
            for &div in divs {
                let (l, ps) = chart_to_varga_signs(&self.chart, div);
                let title = crate::astro::SHODASHVARGA_DEFS
                    .iter()
                    .find(|x| x.0 == div)
                    .map(|x| x.1)
                    .unwrap_or("Varga");
                if draw_kundali(ui, title, l, ps, &self.chart, &self.cfg, sz) {
                    self.show_kundli_designer = true;
                }
                ui.add_space(10.0);
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(i18n::tr(lang, "Click any chart to open Kundli Designer.", "किसी भी कुण्डली पर क्लिक कर डिज़ाइनर खोलें।", "যেকোনো কোষ্ঠীতে ক্লিক করে ডিজাইনার খুলুন।")).small().weak());
    }

    fn topic_bhava(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        let (d1_l, d1_p) = chart_to_varga_signs(&self.chart, 1);
        let sz = (ui.available_width() * 0.36).clamp(220.0, 300.0);
        let stacked = ui.available_width() < 640.0;
        let draw_tbl = |app: &AstroExplorerApp, ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.strong(i18n::tr(lang, "Bhava Cusps", "भाव स्पष्ट", "ভাব স্পষ্ট"));
                    ui.add_space(4.0);
                    egui::Grid::new("bhava_tbl2").striped(true).num_columns(3).spacing([20.0, 5.0]).show(ui, |ui| {
                        for h in [i18n::tr(lang, "House", "भाव", "ভাব"), i18n::tr(lang, "Sign", "राशि", "রাশি"), i18n::tr(lang, "Cusp", "स्पष्ट अंश", "স্পষ্ট ডিগ্রি")] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (i, &lon) in app.chart.houses.iter().enumerate() {
                            ui.label(format!("H{}", i + 1));
                            ui.label(sign_name((lon / 30.0).floor() as usize % 12, lang));
                            ui.label(format_dms(lon));
                            ui.end_row();
                        }
                    });
                });
            });
        };
        if stacked {
            draw_tbl(self, ui);
            ui.add_space(10.0);
            if draw_kundali(ui, "Bhava Chalit", d1_l, d1_p, &self.chart, &self.cfg, sz) {
                self.show_kundli_designer = true;
            }
        } else {
            ui.horizontal_top(|ui| {
                draw_tbl(self, ui);
                ui.add_space(16.0);
                if draw_kundali(ui, "Bhava Chalit", d1_l, d1_p, &self.chart, &self.cfg, sz) {
                    self.show_kundli_designer = true;
                }
            });
        }
    }

    fn topic_upagraha(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
            egui::Grid::new("upg_tbl2").striped(true).num_columns(4).spacing([16.0, 5.0]).show(ui, |ui| {
                for h in ["Upagraha", i18n::tr(lang, "Sign", "राशि", "রাশি"), i18n::tr(lang, "Degree", "अंश", "ডিগ্রি"), i18n::tr(lang, "House", "भाव", "ভাব")] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for u in &self.chart.upagrahas {
                    ui.label(u.name);
                    ui.label(sign_name(u.sign, lang));
                    ui.label(format_dms(u.deg_in_sign));
                    ui.label(format!("H{}", u.house));
                    ui.end_row();
                }
            });
        });
    }

    fn topic_bhin_asht(&mut self, ui: &mut Ui, indices: &[usize]) {
        let lang = self.cfg.language;
        let av = strength::compute_ashtakavarga(&self.chart);
        let dark = self.cfg.theme.dark_mode;
        let ncols = if ui.available_width() < 780.0 { 2 } else { indices.len() };
        let chunks: Vec<&[usize]> = indices.chunks(ncols).collect();
        for chunk in chunks {
            ui.columns(ncols, |cols| {
                for (c_idx, &pi) in chunk.iter().enumerate() {
                    let p = Planet::SEVEN[pi];
                    let sum: u32 = av.bhinna[pi].iter().map(|&x| x as u32).sum();
                    cols[c_idx].vertical(|ui| {
                        card_frame(dark).show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.strong(format!("{} — {} ({sum})", p.name(lang), i18n::tr(lang, "BAV", "भिन्नाष्टक", "ভিন্নাষ্টক")));
                                ui.separator();
                                egui::Grid::new(format!("bav_g_{pi}")).striped(true).num_columns(2).spacing([18.0, 4.0]).show(ui, |ui| {
                                    for s in 0..12 {
                                        let v = av.bhinna[pi][s];
                                        let vcol = if v >= 5 { Color32::from_rgb(28, 128, 62) } else if v <= 2 { Color32::from_rgb(176, 48, 48) } else { ui.visuals().text_color() };
                                        ui.label(sign_name(s, lang));
                                        ui.label(RichText::new(format!("{v}")).strong().color(vcol));
                                        ui.end_row();
                                    }
                                });
                            });
                        });
                    });
                }
            });
            ui.add_space(10.0);
        }
    }

    fn topic_sarva_ashtak(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let av = strength::compute_ashtakavarga(&self.chart);
        let total: u32 = av.sarva.iter().map(|&x| x as u32).sum();
        ui.label(RichText::new(format!("Total SAV Bindus: {total} (classical standard = 337)")).strong());
        ui.add_space(6.0);
        card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
            egui::Grid::new("sav2").striped(true).num_columns(13).spacing([8.0, 5.0]).show(ui, |ui| {
                ui.label(RichText::new("Sign").strong());
                for s in 0..12 { ui.label(RichText::new(i18n::sign_short(s, lang)).strong()); }
                ui.end_row();
                ui.label(RichText::new("SAV").strong());
                for s in 0..12 {
                    let v = av.sarva[s];
                    let col = if v >= 30 { Color32::from_rgb(24, 128, 56) } else if v < 25 { Color32::from_rgb(176, 40, 40) } else { ui.visuals().text_color() };
                    ui.label(RichText::new(format!("{v}")).strong().color(col));
                }
                ui.end_row();
                for (pi, &p) in Planet::SEVEN.iter().enumerate() {
                    ui.label(p.short(lang));
                    for s in 0..12 { ui.label(format!("{}", av.bhinna[pi][s])); }
                    ui.end_row();
                }
            });
        });
    }

    fn topic_maitri(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        card_frame(dark).show(ui, |ui| {
            egui::Grid::new("maitri2").striped(true).num_columns(8).spacing([14.0, 6.0]).show(ui, |ui| {
                ui.label("");
                for &b in &Planet::SEVEN { ui.label(RichText::new(b.short(lang)).strong()); }
                ui.end_row();
                for &a in &Planet::SEVEN {
                    ui.label(RichText::new(a.short(lang)).strong());
                    for &b in &Planet::SEVEN {
                        let rel = strength::compound_friendship(&self.chart, a, b);
                        let col = match rel {
                            "Best Friend" => Color32::from_rgb(24, 128, 56),
                            "Friend" => if dark { Color32::from_rgb(248, 206, 86) } else { Color32::from_rgb(138, 76, 14) },
                            "Enemy" => Color32::from_rgb(198, 92, 18),
                            "Bitter Enemy" => Color32::from_rgb(176, 40, 40),
                            _ => ui.visuals().text_color(),
                        };
                        ui.label(RichText::new(rel).color(col).strong());
                    }
                    ui.end_row();
                }
            });
        });
    }

    fn topic_karakas(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let j = strength::compute_jaimini(&self.chart);
        card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
            egui::Grid::new("karakas_g").striped(true).num_columns(4).spacing([14.0, 5.0]).show(ui, |ui| {
                for h in ["Karaka", "Code", i18n::tr(lang, "Planet", "ग्रह", "গ্রহ"), i18n::tr(lang, "Sign", "राशि", "রাশি")] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for k in j.karakas {
                    ui.label(k.title);
                    ui.label(RichText::new(k.code).strong());
                    ui.label(k.planet.name(lang));
                    ui.label(format!("{} {}", sign_name(k.sign, lang), format_dms(k.deg_in_sign)));
                    ui.end_row();
                }
            });
        });
    }

    fn topic_shani(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let (tc, _) = transits::compute_transits(&self.chart, self.t_dt.year(), self.t_dt.month(), self.t_dt.day(), 12, 0);
        let moon_s = self.chart.planets[Planet::Moon.index()].sign;
        let sat_s = tc.planets[Planet::Saturn.index()].sign;
        card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
            ui.label(format!("{}: {}", i18n::tr(lang, "Natal Moon Sign", "जन्म चन्द्र राशि", "জন্ম চন্দ্র রাশি"), sign_name(moon_s, lang)));
            ui.label(format!("{}: {}", i18n::tr(lang, "Transit Saturn", "गोचर शनि", "গোচর শনি"), sign_name(sat_s, lang)));
            ui.add_space(8.0);
            if let Some(ss) = dasha::sade_sati_status(moon_s, sat_s) {
                badge(ui, ss.phase, Color32::WHITE, Color32::from_rgb(176, 48, 48));
                ui.add_space(4.0);
                ui.label(ss.description);
            } else {
                badge(ui, "Inactive", Color32::WHITE, Color32::from_rgb(38, 120, 68));
                ui.label(i18n::tr(lang, "Sade Sati is NOT currently active.", "वर्तमान में साढ़ेसाती सक्रिय नहीं है।", "বর্তমানে সাড়েসাতি সক্রিয় নেই।"));
            }
        });
    }

    fn topic_shadbala(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let rows = strength::compute_shadbala(&self.chart);
        card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
            ui.vertical(|ui| {
                egui::Grid::new("sb2").striped(true).num_columns(10).spacing([12.0, 5.0]).show(ui, |ui| {
                    for h in [i18n::tr(lang, "Planet", "ग्रह", "গ্রহ"), "Sthana", "Dig", "Kala", "Chesta", "Naisargika", "Drik", "Rupas", "Req", "Status"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in &rows {
                        ui.label(r.planet.name(lang));
                        ui.label(format!("{:.1}", r.sthana));
                        ui.label(format!("{:.1}", r.dig));
                        ui.label(format!("{:.1}", r.kala));
                        ui.label(format!("{:.1}", r.chesta));
                        ui.label(format!("{:.1}", r.naisargika));
                        ui.label(format!("{:.1}", r.drik));
                        ui.label(RichText::new(format!("{:.2}", r.total_rupas)).strong());
                        ui.label(format!("{:.1}", r.min_required_rupas));
                        let bg = if r.status == "Strong" { Color32::from_rgb(28, 128, 62) } else { Color32::from_rgb(176, 48, 48) };
                        badge(ui, r.status, Color32::WHITE, bg);
                        ui.end_row();
                    }
                });
                ui.add_space(10.0);
                for r in &rows {
                    ui.horizontal(|ui| {
                        ui.add_sized([82.0, 18.0], egui::Label::new(RichText::new(r.planet.name(lang)).strong()));
                        ui.add(
                            egui::ProgressBar::new((r.total_rupas / 10.0).clamp(0.0, 1.0) as f32)
                                .fill(if r.status == "Strong" { Color32::from_rgb(217, 107, 24) } else { Color32::from_rgb(168, 92, 42) })
                                .desired_width(240.0),
                        );
                        ui.label(RichText::new(format!("{:.2} / {:.1} rupas", r.total_rupas, r.min_required_rupas)).small().strong());
                    });
                }
            });
        });
    }

    fn topic_conjunctions(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let conjs = yogas::detect_conjunctions(&self.chart);
        if conjs.is_empty() {
            ui.label(i18n::tr(lang, "No planetary conjunctions present.", "कोई ग्रह युति नहीं है।", "কোনো গ্রহ যুতি নেই।"));
        } else {
            for (h, s, list) in conjs {
                let ns: Vec<&str> = list.iter().map(|p| p.name(lang)).collect();
                card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
                    ui.label(RichText::new(format!("{} {h} ({}): {}", i18n::tr(lang, "House", "भाव", "ভাব"), sign_name(s, lang), ns.join(" + "))).strong());
                });
                ui.add_space(4.0);
            }
        }
    }

    fn topic_vimshottari(&mut self, ui: &mut Ui, scale: f64) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        let mahas = dasha::vimshottari_dashas(&self.chart, scale);
        let sm = self.selected_maha.min(mahas.len() - 1);
        let sa = self.selected_antar.min(mahas[sm].sub.len() - 1);
        let draw_maha = |app: &mut AstroExplorerApp, ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.strong(i18n::tr(lang, "Mahadasha", "महादशा", "মহাদশা"));
                    ui.separator();
                    ScrollArea::vertical().id_salt("md_scr").max_height(360.0).show(ui, |ui| {
                        for (i, m) in mahas.iter().enumerate() {
                            if ui.selectable_label(i == sm, format!("{}  ({} -> {})", m.lord.name(lang), m.start, m.end)).clicked() {
                                app.selected_maha = i;
                                app.selected_antar = 0;
                            }
                        }
                    });
                });
            });
        };
        let draw_antar = |app: &mut AstroExplorerApp, ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.strong(format!("{} — {}", mahas[sm].lord.name(lang), i18n::tr(lang, "Antardasha", "अंतरदशा", "অন্তর্দশা")));
                    ui.separator();
                    ScrollArea::vertical().id_salt("ad_scr").max_height(360.0).show(ui, |ui| {
                        for (j, a) in mahas[sm].sub.iter().enumerate() {
                            if ui.selectable_label(j == sa, format!("{}  ({} -> {})", a.lord.name(lang), a.start, a.end)).clicked() {
                                app.selected_antar = j;
                            }
                        }
                    });
                });
            });
        };
        let draw_prat = |ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.strong(format!("{} — {}", mahas[sm].sub[sa].lord.name(lang), i18n::tr(lang, "Pratyantardasha", "प्रत्यंतर दशा", "প্রত্যন্তর দশা")));
                    ui.separator();
                    ScrollArea::vertical().id_salt("pd_scr").max_height(360.0).show(ui, |ui| {
                        for p in &mahas[sm].sub[sa].sub {
                            ui.label(format!("{}  ({} -> {})", p.lord.name(lang), p.start, p.end));
                        }
                    });
                });
            });
        };
        if ui.available_width() < 760.0 {
            draw_maha(self, ui);
            ui.add_space(8.0);
            draw_antar(self, ui);
            ui.add_space(8.0);
            draw_prat(ui);
        } else {
            ui.columns(3, |cols| {
                draw_maha(self, &mut cols[0]);
                draw_antar(self, &mut cols[1]);
                draw_prat(&mut cols[2]);
            });
        }
    }

    fn topic_yogini(&mut self, ui: &mut Ui) {
        card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
            egui::Grid::new("yog2").striped(true).num_columns(5).spacing([14.0, 5.0]).show(ui, |ui| {
                for h in ["Yogini", "Lord", "Start", "End", "Years"] { ui.label(RichText::new(h).strong()); }
                ui.end_row();
                for y in dasha::yogini_dashas(&self.chart) {
                    ui.label(y.name); ui.label(y.lord); ui.label(y.start.to_string()); ui.label(y.end.to_string()); ui.label(format!("{:.2}", y.years)); ui.end_row();
                }
            });
        });
    }

    fn topic_predictions(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        card_frame(dark).show(ui, |ui| {
            ui.strong(i18n::tr(lang, "General Lagna Prediction", "सामान्य लग्न फलादेश", "সাধারণ লগ্ন ফলাফল"));
            ui.add_space(4.0);
            ui.label(i18n::general_prediction_for_lagna(self.chart.lagna_sign, lang));
        });
        ui.add_space(10.0);
        ui.strong(i18n::tr(lang, "Detected Yogas", "प्रमुख योग", "প্রধান যোগসমূহ"));
        for y in yogas::detect_yogas(&self.chart) {
            card_frame(dark).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(y.name).strong());
                    badge(ui, y.strength, Color32::WHITE, NAVY);
                    ui.label(RichText::new(y.category).small().weak());
                });
                ui.label(y.description);
            });
            ui.add_space(4.0);
        }
    }

    fn topic_kp(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        let kp = strength::compute_kp(&self.chart);
        let cusps = strength::compute_kp_cusps(&self.chart);
        let sigs = strength::compute_kp_significators(&self.chart);
        let draw_planets = |ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.strong("KP Planets (Sign / Star / Sub)");
                    ui.separator();
                    egui::Grid::new("kpp").striped(true).num_columns(4).spacing([12.0, 4.0]).show(ui, |ui| {
                        for h in ["Body", "Sign", "Star", "Sub"] { ui.label(RichText::new(h).strong()); }
                        ui.end_row();
                        for r in &kp {
                            ui.label(&r.label);
                            ui.label(r.sign_lord.name(lang));
                            ui.label(r.star_lord.name(lang));
                            ui.label(RichText::new(r.sub_lord.name(lang)).strong());
                            ui.end_row();
                        }
                    });
                });
            });
        };
        let draw_cusps = |ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.strong("KP House Cusps");
                    ui.separator();
                    egui::Grid::new("kpc").striped(true).num_columns(4).spacing([12.0, 4.0]).show(ui, |ui| {
                        for h in ["Cusp", "Lon", "Star", "Sub"] { ui.label(RichText::new(h).strong()); }
                        ui.end_row();
                        for r in &cusps {
                            ui.label(&r.label);
                            ui.label(format_dms(r.lon));
                            ui.label(r.star_lord.name(lang));
                            ui.label(r.sub_lord.name(lang));
                            ui.end_row();
                        }
                    });
                });
            });
        };
        if ui.available_width() < 740.0 {
            draw_planets(ui);
            ui.add_space(10.0);
            draw_cusps(ui);
        } else {
            ui.columns(2, |cols| {
                draw_planets(&mut cols[0]);
                draw_cusps(&mut cols[1]);
            });
        }
        ui.add_space(10.0);
        card_frame(dark).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.strong("KP House Significators (4-Level)");
                ui.separator();
                egui::Grid::new("kps").striped(true).num_columns(4).spacing([14.0, 4.0]).show(ui, |ui| {
                    for h in ["House", "Lord", "Occupants", "Significators"] { ui.label(RichText::new(h).strong()); }
                    ui.end_row();
                    for s in sigs {
                        let occ: Vec<&str> = s.occupants.iter().map(|p| p.short(lang)).collect();
                        let list: Vec<&str> = s.significators.iter().map(|p| p.short(lang)).collect();
                        ui.label(format!("H{} ({})", s.house, i18n::sign_short(s.cusp_sign, lang)));
                        ui.label(s.lord.short(lang));
                        ui.label(if occ.is_empty() { "-".into() } else { occ.join(", ") });
                        ui.label(list.join(", "));
                        ui.end_row();
                    }
                });
            });
        });
    }

    fn topic_jaimini(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let j = strength::compute_jaimini(&self.chart);
        let (d1_l, d1_p) = chart_to_varga_signs(&self.chart, 1);
        let sz = (ui.available_width() * 0.4).clamp(220.0, 290.0);
        ui.horizontal_wrapped(|ui| {
            draw_kundali(ui, "Jaimini Rasi", d1_l, d1_p, &self.chart, &self.cfg, sz);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
                    ui.label(format!("Arudha Lagna (AL): {}", sign_name(j.arudha_lagna_sign, lang)));
                    ui.label(format!("Upapada Lagna (UL): {}", sign_name(j.upapada_lagna_sign, lang)));
                    ui.label(format!("Karakamsha: {}", sign_name(j.karakamsha_sign, lang)));
                });
                ui.add_space(8.0);
                self.topic_karakas(ui);
            });
        });
    }

    fn topic_transits(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        if self.t_playing && self.t_last_tick.elapsed().as_millis() >= 250 {
            self.step_transits();
            self.t_last_tick = Instant::now();
            ui.ctx().request_repaint();
        }
        let (tchart, rows) = transits::compute_transits(
            &self.chart,
            self.t_dt.year(),
            self.t_dt.month(),
            self.t_dt.day(),
            self.t_dt.hour(),
            self.t_dt.minute(),
        );
        let avail_w = ui.available_width();
        let wheel_sz = (avail_w * 0.30).clamp(245.0, 355.0);
        let draw_controls = |app: &mut AstroExplorerApp, ui: &mut Ui| {
            ui.vertical(|ui| {
                ui.set_width(180.0);
                card_frame(dark).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(156.0);
                        ui.strong(i18n::tr(lang, "Date & Rate", "तिथि एवं गति", "তারিখ ও গতি"));
                        ui.label(format!("{:04}-{:02}-{:02}  {:02}:{:02}", app.t_dt.year(), app.t_dt.month(), app.t_dt.day(), app.t_dt.hour(), app.t_dt.minute()));
                        ui.separator();
                        ui.radio_value(&mut app.t_unit, TransitUnit::Minutes, "Minutes");
                        ui.radio_value(&mut app.t_unit, TransitUnit::Hour, "Hour");
                        ui.radio_value(&mut app.t_unit, TransitUnit::Days, "Days");
                        ui.radio_value(&mut app.t_unit, TransitUnit::Months, "Months");
                        ui.radio_value(&mut app.t_unit, TransitUnit::Years, "Years");
                        ui.horizontal(|ui| {
                            ui.label("Factor:");
                            ui.add(egui::DragValue::new(&mut app.t_factor).range(1..=30));
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("Step +").clicked() { app.step_transits(); }
                            if ui.button("Now").clicked() { app.t_dt = Local::now().naive_local(); }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Play").clicked() { app.t_playing = true; app.t_last_tick = Instant::now(); }
                            if ui.button("Stop").clicked() { app.t_playing = false; }
                        });
                    });
                });
            });
        };
        let draw_table = |ui: &mut Ui| {
            ui.vertical(|ui| {
                ui.strong(i18n::tr(lang, "Planetary Positions", "गोचर ग्रह स्थिति", "গোচর গ্রহ অবস্থান"));
                egui::Frame::none()
                    .fill(if dark { Color32::from_rgb(38, 26, 16) } else { Color32::from_rgb(255, 248, 214) })
                    .stroke(Stroke::new(1.0_f32, CARD_BORDER))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        egui::Grid::new("tr_tbl").striped(true).num_columns(5).spacing([10.0, 4.0]).show(ui, |ui| {
                            for h in ["Body", "Position", "From Moon", "From Lagna", "Effect"] {
                                ui.label(RichText::new(h).strong().small());
                            }
                            ui.end_row();
                            for r in &rows {
                                let name_col = if dark { Color32::from_rgb(250, 232, 192) } else { NAVY };
                                ui.label(RichText::new(format!("{}{}", r.planet.short(lang), if r.retrograde && !matches!(r.planet, Planet::Rahu | Planet::Ketu) { "R" } else { "" })).strong().color(name_col));
                                ui.label(RichText::new(format!("{} {}", format_dms(r.deg_in_sign), i18n::sign_short(r.transit_sign, lang))).color(name_col));
                                ui.label(format!("H{}", r.house_from_moon));
                                ui.label(format!("H{}", r.house_from_lagna));
                                ui.label(RichText::new(i18n::effect_label(r.effect, lang)).strong().color(match r.effect {
                                    "Favorable" => Color32::from_rgb(28, 128, 62),
                                    "Challenging" => Color32::from_rgb(184, 52, 16),
                                    _ => if dark { Color32::from_rgb(212, 184, 138) } else { Color32::from_rgb(96, 68, 36) },
                                }));
                                ui.end_row();
                            }
                        });
                    });
                ui.add_space(6.0);
                egui::Frame::none()
                    .fill(Color32::from_rgb(22, 14, 9))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 108, 38)))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        egui::Grid::new("tr_leg").num_columns(3).spacing([14.0, 4.0]).show(ui, |ui| {
                            for (i, &p) in Planet::ALL.iter().enumerate() {
                                ui.label(RichText::new(format!("● {}", p.name(lang))).color(transit_planet_color(p)).small());
                                if i % 3 == 2 { ui.end_row(); }
                            }
                        });
                    });
            });
        };
        if avail_w < 960.0 {
            ui.horizontal_top(|ui| {
                draw_transit_wheel(ui, self.chart.lagna_sign, &tchart, &self.cfg, wheel_sz.min(340.0));
                ui.add_space(12.0);
                draw_controls(self, ui);
            });
            ui.add_space(10.0);
            draw_table(ui);
        } else {
            ui.horizontal_top(|ui| {
                draw_transit_wheel(ui, self.chart.lagna_sign, &tchart, &self.cfg, wheel_sz);
                ui.add_space(12.0);
                draw_controls(self, ui);
                ui.add_space(12.0);
                draw_table(ui);
            });
        }
    }

    fn topic_marriage(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            card_frame(dark).show(ui, |ui| {
                ui.strong(format!("Person A: {}", self.profile.name));
                let m = &self.chart.planets[1];
                ui.label(format!("{} | {}", sign_name(m.sign, lang), i18n::nakshatra_name(m.nakshatra_idx, lang)));
            });
            card_frame(dark).show(ui, |ui| {
                ui.strong("Person B");
                changed |= ui.text_edit_singleline(&mut self.partner.name).changed();
                ui.horizontal_wrapped(|ui| {
                    changed |= ui.add(egui::DragValue::new(&mut self.partner.day).range(1..=31)).changed();
                    changed |= ui.add(egui::DragValue::new(&mut self.partner.month).range(1..=12)).changed();
                    changed |= ui.add(egui::DragValue::new(&mut self.partner.year).range(1900..=2100)).changed();
                    changed |= ui.add(egui::DragValue::new(&mut self.partner.hour).range(0..=23)).changed();
                    changed |= ui.add(egui::DragValue::new(&mut self.partner.minute).range(0..=59)).changed();
                });
                ui.horizontal(|ui| {
                    ui.label(format!("City ({}):", self.partner.place));
                    ui.add(egui::TextEdit::singleline(&mut self.partner_city_query).hint_text("Search city...").desired_width(140.0));
                });
                if !self.partner_city_query.is_empty() {
                    if let Some(c) = search_cities(&self.partner_city_query).first() {
                        if ui.button(format!("Use {}", c.name)).clicked() {
                            self.partner.place = c.name.into();
                            self.partner.country = c.country.into();
                            self.partner.latitude = c.lat;
                            self.partner.longitude = c.lon;
                            self.partner.tz_offset_hours = c.tz;
                            self.partner_city_query.clear();
                            changed = true;
                        }
                    }
                }
            });
        });
        if changed { self.recompute(); }
        let res = matchmaking::compute_ashtakoota(&self.chart, &self.partner_chart);
        ui.add_space(8.0);
        card_frame(dark).show(ui, |ui| {
            ui.label(RichText::new(format!("{:.1} / 36 — {}", res.total, res.verdict)).size(22.8).strong());
            ui.add(egui::ProgressBar::new(res.total / 36.0).desired_width(320.0));
            ui.label(format!("Manglik: {} = {}  |  {} = {}", self.profile.name, if res.boy_manglik { "Yes" } else { "No" }, self.partner.name, if res.girl_manglik { "Yes" } else { "No" }));
            ui.add_space(6.0);
            egui::Grid::new("mk_g").striped(true).num_columns(4).spacing([14.0, 5.0]).show(ui, |ui| {
                for h in ["Koota", "Score", "Max", "Interpretation"] { ui.label(RichText::new(h).strong()); }
                ui.end_row();
                for k in res.kootas {
                    ui.label(k.name); ui.label(format!("{:.1}", k.score)); ui.label(format!("{:.0}", k.max_points)); ui.label(k.note); ui.end_row();
                }
            });
        });
    }

    fn topic_varshaphal(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let dark = self.cfg.theme.dark_mode;
        ui.horizontal(|ui| {
            ui.label("Year:");
            ui.add(egui::DragValue::new(&mut self.varsha_year).range(self.profile.year..=2200));
        });
        let vp = strength::compute_varshaphal(&self.chart, self.varsha_year);
        let (_, d1_p) = chart_to_varga_signs(&self.chart, 1);
        let sz = (ui.available_width() * 0.34).clamp(220.0, 290.0);
        let draw_tbl = |ui: &mut Ui| {
            card_frame(dark).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("Age: {}  |  Varsha Lagna: {}  |  Muntha: {} (H{})  |  Year Lord: {}", vp.age_year, sign_name(vp.varsha_lagna_sign, lang), sign_name(vp.muntha_sign, lang), vp.muntha_house, vp.year_lord.name(lang))).strong());
                    ui.separator();
                    egui::Grid::new("vp_s").striped(true).num_columns(3).spacing([14.0, 5.0]).show(ui, |ui| {
                        for h in ["Saham", "Sign", "Longitude"] { ui.label(RichText::new(h).strong()); }
                        ui.end_row();
                        for (n, lon, s) in vp.sahams {
                            ui.label(n); ui.label(sign_name(s, lang)); ui.label(format_dms(lon)); ui.end_row();
                        }
                    });
                });
            });
        };
        if ui.available_width() < 680.0 {
            draw_tbl(ui);
            ui.add_space(10.0);
            draw_kundali(ui, "Varsha Lagna", vp.varsha_lagna_sign, d1_p, &self.chart, &self.cfg, sz);
        } else {
            ui.horizontal_top(|ui| {
                draw_kundali(ui, "Varsha Lagna", vp.varsha_lagna_sign, d1_p, &self.chart, &self.cfg, sz);
                ui.add_space(14.0);
                draw_tbl(ui);
            });
        }
    }

    fn draw_pdf_page_checkboxes(&mut self, ui: &mut Ui) {
        let rp = &mut self.cfg.report;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Select All (6)").clicked() {
                rp.include_cover = true;
                rp.include_panchang = true;
                rp.include_vargas = true;
                rp.include_predictions = true;
                rp.include_shodash = true;
                rp.include_ashtakavarga = true;
                rp.include_dasha = true;
                rp.include_shadbala = true;
                rp.include_jaimini_kp = true;
                rp.include_yogas = true;
            }
            if ui.button("Compact (3)").clicked() {
                rp.include_cover = true;
                rp.include_panchang = true;
                rp.include_vargas = true;
                rp.include_predictions = true;
                rp.include_shodash = false;
                rp.include_ashtakavarga = false;
                rp.include_dasha = false;
                rp.include_shadbala = true;
                rp.include_jaimini_kp = true;
                rp.include_yogas = true;
            }
            if ui.button("Charts Only").clicked() {
                rp.include_cover = false;
                rp.include_panchang = false;
                rp.include_vargas = true;
                rp.include_predictions = false;
                rp.include_shodash = true;
                rp.include_ashtakavarga = false;
                rp.include_dasha = false;
                rp.include_shadbala = false;
                rp.include_jaimini_kp = false;
                rp.include_yogas = false;
            }
            if ui.button("Clear All").clicked() {
                rp.include_cover = false;
                rp.include_panchang = false;
                rp.include_vargas = false;
                rp.include_predictions = false;
                rp.include_shodash = false;
                rp.include_ashtakavarga = false;
                rp.include_dasha = false;
                rp.include_shadbala = false;
                rp.include_jaimini_kp = false;
                rp.include_yogas = false;
            }
        });
        ui.add_space(6.0);
        ui.checkbox(&mut rp.include_cover, RichText::new("Cover Page & Birth Summary").strong());
        ui.add_enabled_ui(rp.include_cover, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.checkbox(&mut rp.include_panchang, "Include Panchang (Tithi, Vara, Yoga, Karana)");
            });
        });
        ui.checkbox(&mut rp.include_vargas, RichText::new("Lagna, D9, D10 Charts & Planetary Positions").strong());
        ui.add_enabled_ui(rp.include_vargas, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.checkbox(&mut rp.include_predictions, "Include General Lagna Overview");
            });
        });
        ui.checkbox(&mut rp.include_shodash, RichText::new("Shodashvarga Divisional Charts (D2–D60)").strong());
        ui.checkbox(&mut rp.include_ashtakavarga, RichText::new("Bhava Cusps, Upagrahas & Ashtakavarga (BAV + SAV)").strong());
        ui.checkbox(&mut rp.include_dasha, RichText::new("Dashas (Vimshottari Mahadasha/Antardasha & Yogini)").strong());
        ui.separator();
        ui.label(RichText::new("Strength, Jaimini, KP & Yogas Page:").strong());
        ui.horizontal_wrapped(|ui| {
            ui.add_space(12.0);
            ui.checkbox(&mut rp.include_shadbala, "Shadbala");
            ui.checkbox(&mut rp.include_jaimini_kp, "Jaimini & KP");
            ui.checkbox(&mut rp.include_yogas, "Detected Yogas");
        });
    }

    fn draw_pdf_export_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_pdf_dialog {
            return;
        }
        let mut open = self.show_pdf_dialog;
        let mut trigger_export = false;
        let mut cancel_clicked = false;
        let dark = self.cfg.theme.dark_mode;
        egui::Window::new("Export PDF — Select Pages")
            .open(&mut open)
            .collapsible(false)
            .default_size([520.0, 440.0])
            .show(ctx, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    ui.label("Choose which pages and sections to include in the generated A4 vector PDF:");
                    ui.add_space(6.0);
                    card_frame(dark).show(ui, |ui| {
                        ui.vertical(|ui| {
                            self.draw_pdf_page_checkboxes(ui);
                        });
                    });
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Chart Style:").strong());
                        for cs in ChartStyle::ALL {
                            ui.selectable_value(&mut self.cfg.chart_style, cs, match cs {
                                ChartStyle::NorthIndian => "North",
                                ChartStyle::SouthIndian => "South",
                                ChartStyle::EastIndian => "East",
                            });
                        }
                        ui.separator();
                        ui.checkbox(&mut self.cfg.report.watermark_enabled, "Watermark");
                        if ui.button(if self.astro_photo_tex.is_some() { "Change Photo" } else { "Add Photo..." }).clicked() {
                            self.pick_astro_photo_action(ui.ctx());
                        }
                    });
                    ui.add_space(8.0);
                    let count = self.cfg.report.selected_pdf_page_count();
                    let count_fg = if count > 0 { Color32::from_rgb(31, 18, 9) } else { Color32::WHITE };
                    let count_bg = if count > 0 { GOLD } else { Color32::from_rgb(176, 48, 48) };
                    ui.horizontal(|ui| {
                        badge(ui, &format!("{count} of 6 page(s) selected"), count_fg, count_bg);
                        ui.add_space(12.0);
                        let exp_btn = egui::Button::new(
                            RichText::new("  Export PDF...  ").strong().color(Color32::WHITE),
                        )
                        .fill(NAVY)
                        .stroke(Stroke::new(1.2_f32, GOLD));
                        if ui.add_enabled(count > 0, exp_btn).clicked() {
                            trigger_export = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel_clicked = true;
                        }
                    });
                });
            });
        self.show_pdf_dialog = open && !cancel_clicked;
        if trigger_export {
            self.run_pdf_export_now();
        }
    }

    fn topic_export(&mut self, ui: &mut Ui) {
        let dark = self.cfg.theme.dark_mode;
        let count = self.cfg.report.selected_pdf_page_count();
        card_frame(dark).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.strong("Offline Report Export (Choose Pages & Save Location)");
                ui.add_space(6.0);
                self.draw_pdf_page_checkboxes(ui);
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let pdf_btn = egui::Button::new(
                        RichText::new(format!("  Export Native PDF ({count} pg)  ")).strong().color(Color32::WHITE),
                    )
                    .fill(NAVY)
                    .stroke(Stroke::new(1.0_f32, GOLD));
                    if ui.add_enabled(count > 0, pdf_btn).clicked() {
                        self.run_pdf_export_now();
                    }
                    if ui.button("Export HTML / SVG (Full Hindi & Bengali Unicode)").clicked() {
                        self.export_html_action();
                    }
                    if ui.button("Export Plain Text (.txt)").clicked() {
                        self.export_txt_action();
                    }
                    if ui.button("Refresh Preview").clicked() {
                        self.export_preview = generate_text_report(&self.chart, &self.cfg);
                    }
                });
                ui.label(RichText::new("Native PDF generates a vector A4 PDF with only the selected pages offline (Latin/English font). Use HTML/SVG for Hindi/Bengali Unicode Print-to-PDF.").small().weak());
            });
        });
        ui.add_space(8.0);
        if self.export_preview.is_empty() {
            self.export_preview = generate_text_report(&self.chart, &self.cfg);
        }
        ui.add(egui::TextEdit::multiline(&mut self.export_preview).desired_width(f32::INFINITY).desired_rows(16).font(egui::TextStyle::Monospace));
    }

    fn draw_db_manager(&mut self, ctx: &egui::Context) {
        if !self.show_db_manager {
            return;
        }
        let mut open = self.show_db_manager;
        let mut import_now: Option<PathBuf> = None;
        let mut do_export = false;
        egui::Window::new("Database Manager (.JKD / .JKP / .MDB / .JSON)")
            .open(&mut open)
            .default_size([640.0, 420.0])
            .show(ctx, |ui| {
                ScrollArea::both().show(ui, |ui| {
                    ui.label("Open legacy Horoscope Explorer .JKD / .JKP / .MDB databases (pure-Rust Jet 3.5 reader, 100% offline!) or Astro Explorer .jkp / .json files using the file explorer.");
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        let browse_btn = egui::Button::new(RichText::new("  Browse File Explorer...  ").strong().color(Color32::WHITE)).fill(NAVY);
                        if ui.add(browse_btn).clicked() {
                            if let Some(p) = jkp::pick_open_file(
                                "Open Astrology Database (.JKD / .JKP / .MDB / .JSON)",
                                &[("Astro Databases", "*.jkd *.JKD *.jkp *.JKP *.mdb *.MDB *.dat *.DAT *.json *.JSON")],
                            ) {
                                self.db_path_input = p.display().to_string();
                                import_now = Some(p);
                            }
                        }
                        if ui.button("Export DB (Choose Location)...").clicked() {
                            do_export = true;
                        }
                        if ui.button("Rescan Local Folders").clicked() {
                            self.discovered_dbs = jkp::discover_local_databases();
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("File path:");
                        ui.add(egui::TextEdit::singleline(&mut self.db_path_input).desired_width(340.0));
                        if ui.button("Inspect / Import").clicked() {
                            let p = PathBuf::from(self.db_path_input.trim());
                            if !self.db_path_input.trim().is_empty() {
                                import_now = Some(p);
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.strong(format!("Discovered Local Databases ({}):", self.discovered_dbs.len()));
                    if self.discovered_dbs.is_empty() {
                        ui.label(RichText::new("No .jkd / .jkp / .mdb / .json files found yet.").small().weak());
                    } else {
                        for p in self.discovered_dbs.clone() {
                            ui.horizontal(|ui| {
                                if ui.button("Import").clicked() {
                                    self.db_path_input = p.display().to_string();
                                    import_now = Some(p.clone());
                                }
                                ui.label(p.display().to_string());
                            });
                        }
                    }
                    ui.add_space(10.0);
                    card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
                        ui.label(RichText::new(&self.db_status).small());
                    });
                });
            });
        if do_export {
            self.export_jkp_action();
        }
        if let Some(p) = import_now {
            self.import_db_path(&p);
        }
        self.show_db_manager = open;
    }

    fn draw_page_designer(&mut self, ctx: &egui::Context) {
        if !self.show_page_designer {
            return;
        }
        let mut open = self.show_page_designer;
        egui::Window::new("Page Designer")
            .open(&mut open)
            .default_size([760.0, 500.0])
            .show(ctx, |ui| {
                ScrollArea::both().show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(220.0);
                            card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.strong("Themes");
                                    for p in ThemeColors::presets() {
                                        if ui.button(&p.name).clicked() { self.cfg.theme = p; }
                                    }
                                    for p in self.cfg.custom_themes.clone() {
                                        if ui.button(format!("* {}", p.name)).clicked() { self.cfg.theme = p; }
                                    }
                                    ui.horizontal(|ui| {
                                        ui.add(egui::TextEdit::singleline(&mut self.new_scheme_name).desired_width(115.0));
                                        if ui.button("Save").clicked() {
                                            let mut t = self.cfg.theme.clone();
                                            t.name = self.new_scheme_name.clone();
                                            self.cfg.custom_themes.push(t);
                                            let _ = self.cfg.save();
                                        }
                                    });
                                });
                            });
                            ui.add_space(6.0);
                            card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.strong("Color Selector");
                                    let row = |ui: &mut Ui, l: &str, rgb: &mut [u8; 3]| {
                                        ui.horizontal(|ui| {
                                            ui.add_sized([132.0, 16.0], egui::Label::new(l));
                                            ui.color_edit_button_srgb(rgb);
                                        });
                                    };
                                    row(ui, "Person's Name", &mut self.cfg.theme.per_name_col);
                                    row(ui, "Top Line", &mut self.cfg.theme.top_line_col);
                                    row(ui, "Heading", &mut self.cfg.theme.heading_col);
                                    row(ui, "Subheading", &mut self.cfg.theme.sub_head_col);
                                    row(ui, "Normal Text", &mut self.cfg.theme.norm_text_col);
                                    row(ui, "Table Background", &mut self.cfg.theme.table_back_col);
                                    row(ui, "Table Header", &mut self.cfg.theme.table_head_col);
                                    row(ui, "Header Text", &mut self.cfg.theme.table_head_text_col);
                                    row(ui, "Company Name", &mut self.cfg.theme.company_name_col);
                                    row(ui, "Company Address", &mut self.cfg.theme.company_address_col);
                                    row(ui, "Circle Border", &mut self.cfg.theme.circle_border_col);
                                    ui.checkbox(&mut self.cfg.theme.dark_mode, "Dark UI Theme");
                                    if ui.button("Save Preferences").clicked() {
                                        let _ = self.cfg.save();
                                        self.status_msg = "Theme saved!".into();
                                    }
                                });
                            });
                        });
                        ui.add_space(12.0);
                        let th = self.cfg.theme.clone();
                        egui::Frame::none()
                            .fill(if th.dark_mode { Color32::from_rgb(28, 19, 13) } else { Color32::from_rgb(255, 250, 232) })
                            .stroke(Stroke::new(1.5_f32, RIBBON_ACTIVE))
                            .rounding(Rounding::same(5.0))
                            .inner_margin(14.0)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(320.0);
                                    ui.label(RichText::new(&self.profile.name).size(18.0).strong().color(c32(th.per_name_col)));
                                    let (lr, _) = ui.allocate_exact_size(Vec2::new(310.0, 2.5), Sense::hover());
                                    ui.painter().rect_filled(lr, 0.0, c32(th.top_line_col));
                                    ui.add_space(4.0);
                                    ui.label(RichText::new("Heading Preview").size(19.2).strong().color(c32(th.heading_col)));
                                    ui.add_space(6.0);
                                    let (l, ps) = chart_to_varga_signs(&self.chart, 1);
                                    if draw_kundali(ui, "Demo Kundli (click)", l, ps, &self.chart, &self.cfg, 250.0) {
                                        self.show_kundli_designer = true;
                                    }
                                    ui.add_space(6.0);
                                    if self.cfg.report.watermark_enabled {
                                        let wm = self.cfg.report.watermark_line();
                                        if !wm.is_empty() {
                                            ui.label(RichText::new(wm).small().color(Color32::from_rgb(184, 108, 32)));
                                        }
                                    }
                                    ui.label(RichText::new(&self.cfg.report.display_name).strong().color(c32(th.company_name_col)));
                                });
                            });
                    });
                });
            });
        self.show_page_designer = open;
    }

    fn draw_kundli_designer(&mut self, ctx: &egui::Context) {
        if !self.show_kundli_designer {
            return;
        }
        let mut open = self.show_kundli_designer;
        egui::Window::new("Kundli Designer")
            .open(&mut open)
            .default_size([560.0, 390.0])
            .show(ctx, |ui| {
                ScrollArea::both().show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(200.0);
                            card_frame(self.cfg.theme.dark_mode).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.strong("Kundli Style");
                                for cs in ChartStyle::ALL {
                                    ui.radio_value(&mut self.cfg.chart_style, cs, cs.label());
                                }
                                ui.separator();
                                ui.add(egui::Slider::new(&mut self.cfg.theme.kun_border_width, 1.0..=6.0).text("Border"));
                                ui.add(egui::Slider::new(&mut self.cfg.theme.kun_line_width, 0.8..=4.0).text("Line"));
                                ui.separator();
                                let row = |ui: &mut Ui, l: &str, rgb: &mut [u8; 3]| {
                                    ui.horizontal(|ui| {
                                        ui.add_sized([115.0, 16.0], egui::Label::new(l));
                                        ui.color_edit_button_srgb(rgb);
                                    });
                                };
                                row(ui, "Background", &mut self.cfg.theme.kun_back);
                                row(ui, "Line Color", &mut self.cfg.theme.kun_line);
                                row(ui, "Border Color", &mut self.cfg.theme.kun_border);
                                row(ui, "Text Color", &mut self.cfg.theme.kun_text);
                                row(ui, "Number Color", &mut self.cfg.theme.kun_num);
                                row(ui, "Lagna Highlight", &mut self.cfg.theme.kun_lagna_highlight);
                                row(ui, "Retrograde", &mut self.cfg.theme.kun_retro);
                                if ui.button("Save").clicked() {
                                    let _ = self.cfg.save();
                                    self.status_msg = "Kundli style saved!".into();
                                }
                                });
                            });
                        });
                        ui.add_space(10.0);
                        let (l, ps) = chart_to_varga_signs(&self.chart, 1);
                        draw_kundali(ui, "Demo Kundli", l, ps, &self.chart, &self.cfg, 290.0);
                    });
                });
            });
        self.show_kundli_designer = open;
    }

    fn draw_options_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_options {
            return;
        }
        let mut open = self.show_options;
        let mut calc_changed = false;
        egui::Window::new("Options")
            .open(&mut open)
            .default_size([560.0, 540.0])
            .show(ctx, |ui| {
                ScrollArea::both().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.options_tab, OptionsTab::City, "City Atlas");
                        ui.selectable_value(&mut self.options_tab, OptionsTab::Country, "Country / GMT");
                        ui.selectable_value(&mut self.options_tab, OptionsTab::Ayanamsha, "Ayanamsha & Rahu");
                        ui.selectable_value(&mut self.options_tab, OptionsTab::YourDetails, "Your Details");
                    });
                    ui.separator();
                    match self.options_tab {
                        OptionsTab::City => {
                            ui.horizontal(|ui| {
                                ui.label("Search:");
                                ui.text_edit_singleline(&mut self.city_query);
                            });
                            ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
                                for city in search_cities(&self.city_query) {
                                    if ui.button(format!("{}, {} ({:.2}, {:.2} | GMT {:+.2})", city.name, city.country, city.lat, city.lon, city.tz)).clicked() {
                                        self.profile.place = city.name.into();
                                        self.profile.country = city.country.into();
                                        self.profile.latitude = city.lat;
                                        self.profile.longitude = city.lon;
                                        self.profile.tz_offset_hours = city.tz;
                                        calc_changed = true;
                                    }
                                }
                            });
                        }
                        OptionsTab::Country => {
                            calc_changed |= ui.text_edit_singleline(&mut self.profile.country).changed();
                            calc_changed |= ui.add(egui::DragValue::new(&mut self.profile.tz_offset_hours).speed(0.25).range(-12.0..=14.0).prefix("GMT ")).changed();
                        }
                        OptionsTab::Ayanamsha => {
                            for a in AyanamshaType::ALL {
                                if ui.radio_value(&mut self.cfg.ayanamsha, a, a.label()).changed() {
                                    calc_changed = true;
                                }
                            }
                            ui.separator();
                            if ui.radio(self.cfg.true_node, "True Node (Spashta)").clicked() {
                                self.cfg.true_node = true;
                                calc_changed = true;
                            }
                            if ui.radio(!self.cfg.true_node, "Mean Node (Madhyama)").clicked() {
                                self.cfg.true_node = false;
                                calc_changed = true;
                            }
                            ui.separator();
                            for h in HouseSystem::ALL {
                                if ui.radio_value(&mut self.cfg.house_system, h, h.label()).changed() {
                                    calc_changed = true;
                                }
                            }
                        }
                        OptionsTab::YourDetails => {
                            let mut pick_photo = false;
                            let mut clear_photo = false;
                            ui.strong("Astrologer Branding (Cover Page, App & Reports)");
                            egui::Grid::new("brand_opts_g").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                                ui.label("Astrologer Name:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.display_name).desired_width(280.0));
                                ui.end_row();
                                ui.label("Title / Specialty:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.astrologer_title).hint_text("e.g., Jyotish Acharya").desired_width(280.0));
                                ui.end_row();
                                ui.label("Phone No.:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.display_phone).desired_width(280.0));
                                ui.end_row();
                                ui.label("Email / Website:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.astrologer_email).hint_text("optional").desired_width(280.0));
                                ui.end_row();
                                ui.label("Address:");
                                ui.add(egui::TextEdit::multiline(&mut self.cfg.report.display_address).desired_rows(2).desired_width(280.0));
                                ui.end_row();
                                ui.label("Report Title:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.report_title).desired_width(280.0));
                                ui.end_row();
                            });
                            ui.separator();
                            ui.strong("Astrologer Photo / Logo (Cover & Watermark)");
                            ui.horizontal(|ui| {
                                if let Some(ref tex) = self.astro_photo_tex {
                                    ui.add(egui::Image::new((tex.id(), Vec2::splat(72.0))).rounding(Rounding::same(36.0)));
                                } else {
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
                                    ui.painter().circle_filled(r.center(), 35.0, if self.cfg.theme.dark_mode { Color32::from_rgb(56, 36, 20) } else { Color32::from_rgb(246, 232, 196) });
                                    ui.painter().circle_stroke(r.center(), 35.0, Stroke::new(1.2_f32, RIBBON_ACTIVE));
                                    ui.painter().text(r.center(), Align2::CENTER_CENTER, "No\nPhoto", FontId::proportional(11.5), ui.visuals().text_color());
                                }
                                ui.add_space(10.0);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        if ui.button("Choose Photo...").clicked() {
                                            pick_photo = true;
                                        }
                                        if ui.add_enabled(!self.cfg.report.astrologer_photo_path.is_empty(), egui::Button::new("Remove")).clicked() {
                                            clear_photo = true;
                                        }
                                    });
                                    ui.checkbox(&mut self.cfg.report.photo_in_watermark, "Show photo as watermark in App, PDF & HTML");
                                    if !self.cfg.report.astrologer_photo_path.is_empty() {
                                        ui.label(RichText::new(&self.cfg.report.astrologer_photo_path).small().weak());
                                    }
                                });
                            });
                            ui.separator();
                            ui.strong("Watermark Portion (App, PDF & HTML)");
                            ui.checkbox(&mut self.cfg.report.watermark_enabled, "Enable Watermark");
                            egui::Grid::new("wm_opts_g").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                                ui.label("WM Name:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.watermark_name).desired_width(280.0));
                                ui.end_row();
                                ui.label("WM Phone:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.watermark_phone).desired_width(280.0));
                                ui.end_row();
                                ui.label("WM Address:");
                                ui.add(egui::TextEdit::singleline(&mut self.cfg.report.watermark_address).desired_width(280.0));
                                ui.end_row();
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui.button("Copy Branding -> Watermark").clicked() {
                                    self.cfg.report.watermark_name = self.cfg.report.display_name.clone();
                                    self.cfg.report.watermark_phone = self.cfg.report.display_phone.clone();
                                    self.cfg.report.watermark_address = self.cfg.report.display_address.clone();
                                }
                                let save_btn = egui::Button::new(RichText::new("  Save Details & Photo  ").strong().color(Color32::WHITE))
                                    .fill(NAVY)
                                    .stroke(Stroke::new(1.0_f32, GOLD));
                                if ui.add(save_btn).clicked() {
                                    let _ = self.cfg.save();
                                    self.status_msg = "Astrologer details, watermark & photo saved!".into();
                                }
                            });
                            if pick_photo {
                                self.pick_astro_photo_action(ui.ctx());
                            }
                            if clear_photo {
                                self.cfg.report.astrologer_photo_path.clear();
                                self.astro_photo_loaded_path.clear();
                                self.astro_photo_tex = None;
                                let _ = self.cfg.save();
                            }
                        }
                    }
                });
            });
        if calc_changed {
            self.recompute();
            let _ = self.cfg.save();
        }
        self.show_options = open;
    }
}

impl eframe::App for AstroExplorerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_visuals(ctx);
        self.draw_menu_bar(ctx);

        match self.screen {
            AppScreen::Entry => {
                self.draw_status_bar(ctx);
                self.draw_entry_screen(ctx);
            }
            AppScreen::Viewer => {
                self.draw_viewer_header(ctx);
                self.draw_status_bar(ctx);
                egui::CentralPanel::default().show(ctx, |ui| {
                    let wm_rect = ui.max_rect();
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        self.view_topic(ui);
                    });
                    // Subtle non-blocking watermark line + faded astrologer photo in lower-right corner
                    if self.cfg.report.watermark_enabled {
                        if self.cfg.report.photo_in_watermark {
                            if let Some(ref tex) = self.astro_photo_tex {
                                let p_sz = 64.0;
                                let p_rect = egui::Rect::from_min_size(
                                    Pos2::new(wm_rect.max.x - p_sz - 14.0, wm_rect.max.y - p_sz - 28.0),
                                    Vec2::splat(p_sz),
                                );
                                ui.painter_at(wm_rect).image(
                                    tex.id(),
                                    p_rect,
                                    egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    Color32::from_white_alpha(48),
                                );
                            }
                        }
                        let wm = self.cfg.report.watermark_line();
                        if !wm.is_empty() {
                            let fg = if self.cfg.theme.dark_mode {
                                Color32::from_rgba_unmultiplied(242, 183, 5, 38)
                            } else {
                                Color32::from_rgba_unmultiplied(154, 78, 18, 34)
                            };
                            ui.painter_at(wm_rect).text(
                                Pos2::new(wm_rect.center().x, wm_rect.max.y - 16.0),
                                Align2::CENTER_CENTER,
                                &wm,
                                FontId::new(15.0, semibold_family()),
                                fg,
                            );
                        }
                    }
                });
            }
        }

        self.draw_page_designer(ctx);
        self.draw_kundli_designer(ctx);
        self.draw_db_manager(ctx);
        self.draw_pdf_export_dialog(ctx);
        self.draw_options_dialog(ctx);

        if self.show_about {
            egui::Window::new("About Astro Explorer")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        draw_brand_emblem(ui, Some(&self.logo_tex), 52.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Astro Explorer").size(19.2).strong().color(if self.cfg.theme.dark_mode { GOLD } else { NAVY }));
                            ui.label("100% Offline Vedic Astrology Suite for Linux (Rust)");
                        });
                    });
                    ui.separator();
                    ui.label("Includes Entry Screen, 28-Topic Navigation Ribbon, North/South/East Kundali, 16 Divisional Charts, Sudarshan Chakra, Animated Visual Transits, Vimshottari/Yogini/Tribhagi Dasha, Sade Sati, Ashtakavarga, Shadbala, Yogas, KP & Jaimini Systems, Varshaphal, Ashtakoota Marriage Matching, Page & Kundli Designers, Native Hindi & Bengali scripts, .JKP Database Import/Export, and Native Vector PDF Export.");
                    if ui.button("Close").clicked() {
                        self.show_about = false;
                    }
                });
        }
    }
}
