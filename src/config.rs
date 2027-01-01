use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AyanamshaType {
    Lahiri,
    Raman,
    Kp,
    FaganBradley,
    Yukteshwar,
    Sayana,
}

impl AyanamshaType {
    pub const ALL: [AyanamshaType; 6] = [
        Self::Lahiri,
        Self::Raman,
        Self::Kp,
        Self::FaganBradley,
        Self::Yukteshwar,
        Self::Sayana,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lahiri => "Lahiri (Chitrapaksha)",
            Self::Raman => "B.V. Raman",
            Self::Kp => "Krishnamurti (KP)",
            Self::FaganBradley => "Fagan-Bradley",
            Self::Yukteshwar => "Sri Yukteshwar",
            Self::Sayana => "Sayana (Tropical)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChartStyle {
    NorthIndian,
    SouthIndian,
    EastIndian,
}

impl ChartStyle {
    pub const ALL: [ChartStyle; 3] = [Self::NorthIndian, Self::SouthIndian, Self::EastIndian];

    pub fn label(self) -> &'static str {
        match self {
            Self::NorthIndian => "North Indian Style",
            Self::SouthIndian => "South Indian Style",
            Self::EastIndian => "East Indian Style",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HouseSystem {
    WholeSign,
    EqualHouse,
}

impl HouseSystem {
    pub const ALL: [HouseSystem; 2] = [Self::WholeSign, Self::EqualHouse];

    pub fn label(self) -> &'static str {
        match self {
            Self::WholeSign => "Whole Sign (Rasi)",
            Self::EqualHouse => "Equal House (Bhava)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    English,
    Hindi,
    Bengali,
}

impl Language {
    pub const ALL: [Language; 3] = [Self::English, Self::Hindi, Self::Bengali];

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Hindi => "हिन्दी (Hindi)",
            Self::Bengali => "বাংলা (Bengali)",
        }
    }
}

/// Matches all 22 visual properties found in Horoscope Explorer Pro 5's THEME1/2/3.ini & GENDAT.INI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub name: String,
    pub dark_mode: bool,
    // Kundli Designer properties
    pub kun_back: [u8; 3],
    pub kun_line: [u8; 3],
    pub kun_border: [u8; 3],
    pub kun_text: [u8; 3],
    pub kun_num: [u8; 3],
    pub kun_lagna_highlight: [u8; 3],
    pub kun_retro: [u8; 3],
    pub kun_line_width: f32,
    pub kun_border_width: f32,
    pub show_degrees: bool,
    // Page Designer properties (exact GENDAT.INI / THEME*.ini set)
    pub top_line_col: [u8; 3],
    pub top_logo_back_col: [u8; 3],
    pub top_logo_col: [u8; 3],
    pub per_name_col: [u8; 3],
    pub front_logo_col: [u8; 3],
    pub front_logo_back_col: [u8; 3],
    pub heading_col: [u8; 3],
    pub sub_head_col: [u8; 3],
    pub norm_text_col: [u8; 3],
    pub table_back_col: [u8; 3],
    pub table_head_col: [u8; 3],
    pub table_head_text_col: [u8; 3],
    pub company_name_col: [u8; 3],
    pub company_address_col: [u8; 3],
    pub circle_border_col: [u8; 3],
    pub accent: [u8; 3],
}

impl ThemeColors {
    /// Matches GENDAT.INI / THEME1.ini ("Black & White-1")
    pub fn black_white_1() -> Self {
        Self {
            name: "Black & White-1".into(),
            dark_mode: false,
            kun_back: [255, 255, 255],
            kun_line: [0, 0, 0],
            kun_border: [0, 0, 0],
            kun_text: [0, 0, 0],
            kun_num: [0, 0, 0],
            kun_lagna_highlight: [244, 244, 244],
            kun_retro: [160, 0, 0],
            kun_line_width: 1.5,
            kun_border_width: 2.5,
            show_degrees: true,
            top_line_col: [0, 0, 0],
            top_logo_back_col: [255, 255, 255],
            top_logo_col: [0, 0, 0],
            per_name_col: [0, 0, 0],
            front_logo_col: [0, 0, 0],
            front_logo_back_col: [255, 255, 255],
            heading_col: [0, 0, 0],
            sub_head_col: [0, 0, 0],
            norm_text_col: [0, 0, 0],
            table_back_col: [255, 255, 255],
            table_head_col: [235, 235, 235],
            table_head_text_col: [0, 0, 0],
            company_name_col: [0, 0, 0],
            company_address_col: [0, 0, 0],
            circle_border_col: [0, 0, 0],
            accent: [196, 98, 22],
        }
    }

    /// Default warm Brown / Black / Orange / Yellow Vedic theme.
    pub fn classic_color() -> Self {
        Self {
            name: "Vedic Saffron & Brown".into(),
            dark_mode: false,
            kun_back: [255, 249, 230],
            kun_line: [120, 62, 18],
            kun_border: [44, 24, 12],
            kun_text: [26, 16, 10],
            kun_num: [198, 92, 16],
            kun_lagna_highlight: [252, 232, 178],
            kun_retro: [184, 52, 12],
            kun_line_width: 1.5,
            kun_border_width: 2.6,
            show_degrees: true,
            top_line_col: [217, 107, 24],
            top_logo_back_col: [252, 242, 206],
            top_logo_col: [52, 28, 12],
            per_name_col: [196, 84, 12],
            front_logo_col: [52, 28, 12],
            front_logo_back_col: [252, 242, 206],
            heading_col: [58, 30, 12],
            sub_head_col: [204, 96, 18],
            norm_text_col: [24, 16, 10],
            table_back_col: [255, 250, 236],
            table_head_col: [244, 198, 92],
            table_head_text_col: [36, 18, 8],
            company_name_col: [58, 30, 12],
            company_address_col: [96, 54, 22],
            circle_border_col: [217, 107, 24],
            accent: [217, 107, 24],
        }
    }

    /// Matches THEME3.ini (black table header with white header text)
    pub fn black_white_2() -> Self {
        Self {
            name: "Black & White-2 (THEME3)".into(),
            dark_mode: false,
            kun_back: [255, 255, 255],
            kun_line: [0, 0, 0],
            kun_border: [0, 0, 0],
            kun_text: [0, 0, 0],
            kun_num: [0, 0, 0],
            kun_lagna_highlight: [240, 240, 240],
            kun_retro: [170, 0, 0],
            kun_line_width: 1.8,
            kun_border_width: 3.0,
            show_degrees: true,
            top_line_col: [0, 0, 0],
            top_logo_back_col: [255, 255, 255],
            top_logo_col: [0, 0, 0],
            per_name_col: [0, 0, 0],
            front_logo_col: [0, 0, 0],
            front_logo_back_col: [255, 255, 255],
            heading_col: [0, 0, 0],
            sub_head_col: [0, 0, 0],
            norm_text_col: [0, 0, 0],
            table_back_col: [255, 255, 255],
            table_head_col: [0, 0, 0],
            table_head_text_col: [255, 255, 255],
            company_name_col: [0, 0, 0],
            company_address_col: [0, 0, 0],
            circle_border_col: [0, 0, 0],
            accent: [30, 30, 30],
        }
    }

    pub fn classic_parchment() -> Self {
        Self {
            name: "Saffron Parchment".into(),
            dark_mode: false,
            kun_back: [255, 249, 232],
            kun_line: [148, 82, 28],
            kun_border: [110, 44, 14],
            kun_text: [38, 20, 10],
            kun_num: [160, 68, 20],
            kun_lagna_highlight: [250, 232, 188],
            kun_retro: [185, 30, 30],
            kun_line_width: 1.5,
            kun_border_width: 2.8,
            show_degrees: true,
            top_line_col: [148, 82, 28],
            top_logo_back_col: [255, 245, 215],
            top_logo_col: [130, 48, 12],
            per_name_col: [130, 40, 10],
            front_logo_col: [130, 48, 12],
            front_logo_back_col: [255, 245, 215],
            heading_col: [118, 42, 12],
            sub_head_col: [152, 68, 22],
            norm_text_col: [38, 22, 12],
            table_back_col: [255, 251, 240],
            table_head_col: [162, 74, 24],
            table_head_text_col: [255, 250, 238],
            company_name_col: [110, 42, 14],
            company_address_col: [80, 50, 30],
            circle_border_col: [148, 82, 28],
            accent: [176, 74, 18],
        }
    }

    pub fn cosmic_dark() -> Self {
        Self {
            name: "Cosmic Dark".into(),
            dark_mode: true,
            kun_back: [26, 18, 12],
            kun_line: [212, 146, 48],
            kun_border: [242, 183, 5],
            kun_text: [250, 238, 212],
            kun_num: [232, 166, 52],
            kun_lagna_highlight: [52, 34, 18],
            kun_retro: [236, 98, 52],
            kun_line_width: 1.5,
            kun_border_width: 2.6,
            show_degrees: true,
            top_line_col: [217, 107, 24],
            top_logo_back_col: [38, 25, 15],
            top_logo_col: [242, 183, 5],
            per_name_col: [248, 196, 72],
            front_logo_col: [242, 183, 5],
            front_logo_back_col: [38, 25, 15],
            heading_col: [248, 196, 72],
            sub_head_col: [224, 148, 52],
            norm_text_col: [244, 232, 208],
            table_back_col: [30, 20, 13],
            table_head_col: [78, 46, 20],
            table_head_text_col: [248, 212, 128],
            company_name_col: [248, 196, 72],
            company_address_col: [204, 176, 132],
            circle_border_col: [217, 107, 24],
            accent: [217, 107, 24],
        }
    }

    pub fn presets() -> Vec<Self> {
        vec![
            Self::classic_color(),
            Self::classic_parchment(),
            Self::black_white_1(),
            Self::black_white_2(),
            Self::cosmic_dark(),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportOptions {
    pub display_name: String,
    pub display_address: String,
    #[serde(default)]
    pub display_phone: String,
    pub report_title: String,
    #[serde(default = "default_true")]
    pub watermark_enabled: bool,
    #[serde(default)]
    pub watermark_name: String,
    #[serde(default)]
    pub watermark_phone: String,
    #[serde(default)]
    pub watermark_address: String,
    #[serde(default)]
    pub astrologer_title: String,
    #[serde(default)]
    pub astrologer_email: String,
    #[serde(default)]
    pub astrologer_photo_path: String,
    #[serde(default = "default_true")]
    pub photo_in_watermark: bool,
    pub include_cover: bool,
    pub include_panchang: bool,
    pub include_vargas: bool,
    #[serde(default = "default_true")]
    pub include_shodash: bool,
    pub include_dasha: bool,
    pub include_ashtakavarga: bool,
    pub include_shadbala: bool,
    pub include_yogas: bool,
    pub include_jaimini_kp: bool,
    pub include_predictions: bool,
}

fn default_true() -> bool {
    true
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self {
            display_name: "Astro Explorer".into(),
            display_address: "Offline Vedic Astrology Suite".into(),
            display_phone: "+91 00000 00000".into(),
            report_title: "Janma Kundali Darshan".into(),
            watermark_enabled: true,
            watermark_name: "Astro Explorer".into(),
            watermark_phone: "+91 00000 00000".into(),
            watermark_address: "Kolkata, India".into(),
            astrologer_title: String::new(),
            astrologer_email: String::new(),
            astrologer_photo_path: String::new(),
            photo_in_watermark: true,
            include_cover: true,
            include_panchang: true,
            include_vargas: true,
            include_shodash: true,
            include_dasha: true,
            include_ashtakavarga: true,
            include_shadbala: true,
            include_yogas: true,
            include_jaimini_kp: true,
            include_predictions: true,
        }
    }
}

impl ReportOptions {
    pub fn selected_pdf_page_count(&self) -> usize {
        let mut n = 0;
        if self.include_cover { n += 1; }
        if self.include_vargas { n += 1; }
        if self.include_shodash { n += 1; }
        if self.include_ashtakavarga { n += 1; }
        if self.include_dasha { n += 1; }
        if self.include_shadbala || self.include_jaimini_kp || self.include_yogas { n += 1; }
        n
    }

    pub fn watermark_line(&self) -> String {
        let mut parts = Vec::new();
        if !self.watermark_name.trim().is_empty() {
            parts.push(self.watermark_name.trim().to_string());
        }
        if !self.astrologer_title.trim().is_empty() {
            parts.push(self.astrologer_title.trim().to_string());
        }
        if !self.watermark_phone.trim().is_empty() {
            parts.push(format!("Ph: {}", self.watermark_phone.trim()));
        }
        if !self.astrologer_email.trim().is_empty() {
            parts.push(self.astrologer_email.trim().to_string());
        }
        if !self.watermark_address.trim().is_empty() {
            parts.push(self.watermark_address.trim().to_string());
        }
        parts.join("  |  ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub ayanamsha: AyanamshaType,
    pub true_node: bool,
    pub house_system: HouseSystem,
    pub chart_style: ChartStyle,
    pub language: Language,
    pub theme: ThemeColors,
    pub custom_themes: Vec<ThemeColors>,
    pub report: ReportOptions,
    pub show_ribbon: bool,
    pub show_status_bar: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ayanamsha: AyanamshaType::Lahiri,
            true_node: true,
            house_system: HouseSystem::WholeSign,
            chart_style: ChartStyle::NorthIndian,
            language: Language::English,
            theme: ThemeColors::classic_color(),
            custom_themes: Vec::new(),
            report: ReportOptions::default(),
            show_ribbon: true,
            show_status_bar: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        #[cfg(target_os = "android")]
        {
            return PathBuf::from("/data/data/org.astroexplorer.app/files/config.json");
        }
        #[cfg(target_os = "windows")]
        {
            let base = std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("AppData").join("Roaming")))
                .unwrap_or_else(|| PathBuf::from("."));
            return base.join("AstroExplorer").join("config.json");
        }
        #[cfg(target_os = "macos")]
        {
            let base = std::env::var_os("HOME")
                .map(|h| PathBuf::from(h).join("Library").join("Application Support"))
                .unwrap_or_else(|| PathBuf::from("."));
            return base.join("AstroExplorer").join("config.json");
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
        {
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
                .unwrap_or_else(|| PathBuf::from("."));
            base.join("astro-explorer").join("config.json")
        }
    }

    pub fn export_dir() -> PathBuf {
        #[cfg(target_os = "android")]
        {
            return PathBuf::from("/storage/emulated/0/Documents/AstroExplorer");
        }
        #[cfg(not(target_os = "android"))]
        {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join("Documents").join("AstroExplorer"))
                .unwrap_or_else(|| PathBuf::from("."))
        }
    }

    pub fn profiles_dir() -> PathBuf {
        Self::config_path()
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("profiles")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&text) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<PathBuf, String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BirthProfile {
    pub name: String,
    pub gender: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub place: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub tz_offset_hours: f64,
    pub notes: String,
}

impl Default for BirthProfile {
    fn default() -> Self {
        Self {
            name: "Sample Native".into(),
            gender: "Male".into(),
            year: 1995,
            month: 8,
            day: 15,
            hour: 10,
            minute: 30,
            second: 0,
            place: "New Delhi".into(),
            country: "India".into(),
            latitude: 28.6139,
            longitude: 77.2090,
            tz_offset_hours: 5.5,
            notes: String::new(),
        }
    }
}

impl BirthProfile {
    pub fn partner_default() -> Self {
        Self {
            name: "Partner Sample".into(),
            gender: "Female".into(),
            year: 1997,
            month: 3,
            day: 21,
            hour: 14,
            minute: 15,
            second: 0,
            place: "Kolkata".into(),
            country: "India".into(),
            latitude: 22.5726,
            longitude: 88.3639,
            tz_offset_hours: 5.5,
            notes: String::new(),
        }
    }

    pub fn save_to_disk(&self) -> Result<PathBuf, String> {
        let dir = AppConfig::profiles_dir();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let safe: String = self
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let filename = if safe.is_empty() { "profile".into() } else { safe };
        let path = dir.join(format!("{filename}.json"));
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(path)
    }

    pub fn delete_from_disk(name: &str) -> Result<(), String> {
        let dir = AppConfig::profiles_dir();
        let safe: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let path = dir.join(format!("{safe}.json"));
        if path.exists() {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn export_db_json(active: &BirthProfile) -> Result<PathBuf, String> {
        let mut list: Vec<BirthProfile> = Self::list_saved()
            .into_iter()
            .filter_map(|(_, p)| Self::load_from_path(&p).ok())
            .collect();
        // Always include the active profile if saved list is empty or doesn't contain it yet
        if !list.iter().any(|p| p.name.eq_ignore_ascii_case(&active.name)) {
            list.push(active.clone());
        }
        let dir = AppConfig::export_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let out = dir.join("astro_explorer_db.jkp");
        crate::jkp::save_jkp_db(&out, &list)
    }

    pub fn merge_db_json(path: &std::path::Path) -> Result<usize, String> {
        let report = crate::jkp::load_jkp_or_db(path)?;
        let mut count = 0;
        for p in report.profiles {
            if p.save_to_disk().is_ok() {
                count += 1;
            }
        }
        Ok(count)
    }

    pub fn list_saved() -> Vec<(String, PathBuf)> {
        let dir = AppConfig::profiles_dir();
        let Ok(rd) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    out.push((stem.to_string(), p));
                }
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    pub fn load_from_path(path: &std::path::Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }
}
