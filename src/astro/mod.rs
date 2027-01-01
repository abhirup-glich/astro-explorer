use crate::config::{AyanamshaType, BirthProfile, HouseSystem, Language};
use std::f64::consts::PI;

pub fn norm360(mut deg: f64) -> f64 {
    deg %= 360.0;
    if deg < 0.0 {
        deg += 360.0;
    }
    deg
}

pub fn norm180(mut deg: f64) -> f64 {
    deg = norm360(deg);
    if deg > 180.0 {
        deg -= 360.0;
    }
    deg
}

pub fn deg2rad(d: f64) -> f64 {
    d * PI / 180.0
}

pub fn rad2deg(r: f64) -> f64 {
    r * 180.0 / PI
}

pub fn format_dms(deg: f64) -> String {
    let d_all = norm360(deg);
    let d = d_all.floor() as i32;
    let m_f = (d_all - d as f64) * 60.0;
    let m = m_f.floor() as i32;
    let s = ((m_f - m as f64) * 60.0).round() as i32;
    let (d, m, s) = if s >= 60 {
        (d, m + 1, 0)
    } else {
        (d, m, s)
    };
    let (d, m) = if m >= 60 { (d + 1, 0) } else { (d, m) };
    format!("{d:02}°{m:02}'{s:02}\"")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Planet {
    Sun = 0,
    Moon = 1,
    Mars = 2,
    Mercury = 3,
    Jupiter = 4,
    Venus = 5,
    Saturn = 6,
    Rahu = 7,
    Ketu = 8,
}

impl Planet {
    pub const ALL: [Planet; 9] = [
        Self::Sun,
        Self::Moon,
        Self::Mars,
        Self::Mercury,
        Self::Jupiter,
        Self::Venus,
        Self::Saturn,
        Self::Rahu,
        Self::Ketu,
    ];

    pub const SEVEN: [Planet; 7] = [
        Self::Sun,
        Self::Moon,
        Self::Mars,
        Self::Mercury,
        Self::Jupiter,
        Self::Venus,
        Self::Saturn,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self, lang: Language) -> &'static str {
        crate::i18n::planet_name(self.index(), lang)
    }

    pub fn short(self, lang: Language) -> &'static str {
        crate::i18n::planet_short(self.index(), lang)
    }

    pub fn exaltation_sign(self) -> Option<usize> {
        match self {
            Self::Sun => Some(0),     // Aries
            Self::Moon => Some(1),    // Taurus
            Self::Mars => Some(9),    // Capricorn
            Self::Mercury => Some(5), // Virgo
            Self::Jupiter => Some(3), // Cancer
            Self::Venus => Some(11),  // Pisces
            Self::Saturn => Some(6),  // Libra
            Self::Rahu => Some(1),    // Taurus (traditional)
            Self::Ketu => Some(7),    // Scorpio
        }
    }

    pub fn debilitation_sign(self) -> Option<usize> {
        self.exaltation_sign().map(|s| (s + 6) % 12)
    }

    pub fn own_signs(self) -> &'static [usize] {
        match self {
            Self::Sun => &[4],
            Self::Moon => &[3],
            Self::Mars => &[0, 7],
            Self::Mercury => &[2, 5],
            Self::Jupiter => &[8, 11],
            Self::Venus => &[1, 6],
            Self::Saturn => &[9, 10],
            Self::Rahu => &[10],
            Self::Ketu => &[7],
        }
    }

    pub fn natural_friends(self) -> &'static [Planet] {
        match self {
            Self::Sun => &[Self::Moon, Self::Mars, Self::Jupiter],
            Self::Moon => &[Self::Sun, Self::Mercury],
            Self::Mars => &[Self::Sun, Self::Moon, Self::Jupiter],
            Self::Mercury => &[Self::Sun, Self::Venus],
            Self::Jupiter => &[Self::Sun, Self::Moon, Self::Mars],
            Self::Venus => &[Self::Mercury, Self::Saturn],
            Self::Saturn => &[Self::Mercury, Self::Venus],
            Self::Rahu => &[Self::Venus, Self::Saturn, Self::Mercury],
            Self::Ketu => &[Self::Mars, Self::Jupiter, Self::Venus],
        }
    }

    pub fn natural_enemies(self) -> &'static [Planet] {
        match self {
            Self::Sun => &[Self::Venus, Self::Saturn],
            Self::Moon => &[],
            Self::Mars => &[Self::Mercury],
            Self::Mercury => &[Self::Moon],
            Self::Jupiter => &[Self::Mercury, Self::Venus],
            Self::Venus => &[Self::Sun, Self::Moon],
            Self::Saturn => &[Self::Sun, Self::Moon, Self::Mars],
            Self::Rahu => &[Self::Sun, Self::Moon, Self::Mars],
            Self::Ketu => &[Self::Sun, Self::Moon],
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx % 9]
    }
}

pub fn sign_name(sign: usize, lang: Language) -> &'static str {
    crate::i18n::sign_name(sign, lang)
}

pub fn sign_lord(sign: usize) -> Planet {
    match sign % 12 {
        0 | 7 => Planet::Mars,
        1 | 6 => Planet::Venus,
        2 | 5 => Planet::Mercury,
        3 => Planet::Moon,
        4 => Planet::Sun,
        8 | 11 => Planet::Jupiter,
        _ => Planet::Saturn,
    }
}

pub const NAKSHATRA_NAMES: [&str; 27] = [
    "Ashwini", "Bharani", "Krittika", "Rohini", "Mrigashira", "Ardra",
    "Punarvasu", "Pushya", "Ashlesha", "Magha", "Purva Phalguni", "Uttara Phalguni",
    "Hasta", "Chitra", "Swati", "Vishakha", "Anuradha", "Jyeshtha",
    "Mula", "Purva Ashadha", "Uttara Ashadha", "Shravana", "Dhanishta", "Shatabhisha",
    "Purva Bhadrapada", "Uttara Bhadrapada", "Revati",
];

pub const VIMSHOTTARI_ORDER: [Planet; 9] = [
    Planet::Ketu,
    Planet::Venus,
    Planet::Sun,
    Planet::Moon,
    Planet::Mars,
    Planet::Rahu,
    Planet::Jupiter,
    Planet::Saturn,
    Planet::Mercury,
];

pub const VIMSHOTTARI_YEARS: [f64; 9] = [7.0, 20.0, 6.0, 10.0, 7.0, 18.0, 16.0, 19.0, 17.0];

pub fn nakshatra_info(sidereal_lon: f64) -> (usize, &'static str, u8, Planet) {
    let lon = norm360(sidereal_lon);
    let span = 360.0 / 27.0; // 13°20'
    let idx = (lon / span).floor() as usize % 27;
    let within = lon - (idx as f64) * span;
    let pada = ((within / (span / 4.0)).floor() as u8).clamp(0, 3) + 1;
    let lord = VIMSHOTTARI_ORDER[idx % 9];
    (idx, NAKSHATRA_NAMES[idx], pada, lord)
}

pub fn julian_day_ut(year: i32, month: u32, day: u32, ut_hour: f64) -> f64 {
    let (mut y, mut m) = (year, month as i32);
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = y / 100;
    let b = 2 - a + a / 4;
    let d_frac = day as f64 + ut_hour / 24.0;
    (365.25 * (y + 4716) as f64).floor()
        + (30.6001 * (m + 1) as f64).floor()
        + d_frac
        + b as f64
        - 1524.5
}

pub fn ayanamsha_degrees(jd_ut: f64, mode: AyanamshaType) -> f64 {
    let t = (jd_ut - 2451545.0) / 36525.0; // Julian centuries since J2000.0
    let precess = 1.396971278 * t + 0.0003086 * t * t;
    match mode {
        AyanamshaType::Sayana => 0.0,
        // Lahiri (Chitrapaksha): ~23°51'25.5" at J2000.0
        AyanamshaType::Lahiri => 23.8570923 + precess,
        // B.V. Raman: ~1°26' less than Lahiri
        AyanamshaType::Raman => 22.416667 + precess,
        // KP (Krishnamurti): ~0°06' less than Lahiri
        AyanamshaType::Kp => 23.758056 + precess,
        // Fagan-Bradley: ~24°44'11" at J2000.0
        AyanamshaType::FaganBradley => 24.7364 + precess,
        // Sri Yukteshwar
        AyanamshaType::Yukteshwar => 22.478 + precess,
    }
}

/// Returns (longitude_deg, speed_deg_per_day) in geocentric tropical ecliptic coordinates
/// using Keplerian orbital elements (J2000.0, Meeus Ch. 31/33) with major lunar perturbations.
fn kepler_solve(m_rad: f64, e: f64) -> f64 {
    let mut ea = m_rad + e * m_rad.sin() * (1.0 + e * m_rad.cos());
    for _ in 0..8 {
        let f = ea - e * ea.sin() - m_rad;
        let fp = 1.0 - e * ea.cos();
        ea -= f / fp;
    }
    ea
}

#[derive(Clone, Copy)]
struct OrbitalElements {
    l0: f64, l1: f64,
    e0: f64, e1: f64,
    w0: f64, w1: f64, // longitude of perihelion
    o0: f64, o1: f64, // ascending node
    i0: f64, i1: f64, // inclination
    a: f64,           // semi-major axis (AU)
}

fn helio_xyz(el: OrbitalElements, d: f64) -> (f64, f64, f64) {
    let t = d / 36525.0;
    let l = norm360(el.l0 + el.l1 * d);
    let e = el.e0 + el.e1 * t;
    let w_bar = norm360(el.w0 + el.w1 * t);
    let omega = norm360(el.o0 + el.o1 * t);
    let inc = deg2rad(el.i0 + el.i1 * t);
    let arg_p = deg2rad(norm360(w_bar - omega));
    let m = deg2rad(norm360(l - w_bar));
    let ea = kepler_solve(m, e);
    let xv = el.a * (ea.cos() - e);
    let yv = el.a * (1.0 - e * e).sqrt() * ea.sin();
    let v = yv.atan2(xv);
    let r = (xv * xv + yv * yv).sqrt();
    let om = deg2rad(omega);
    let u = v + arg_p;
    let xh = r * (om.cos() * u.cos() - om.sin() * u.sin() * inc.cos());
    let yh = r * (om.sin() * u.cos() + om.cos() * u.sin() * inc.cos());
    let zh = r * (u.sin() * inc.sin());
    (xh, yh, zh)
}

fn sun_earth_xyz(d: f64) -> (f64, f64, f64, f64) {
    // Returns (sun_lon_tropical, earth_x, earth_y, earth_z)
    let t = d / 36525.0;
    let m = deg2rad(norm360(357.52911 + 35999.05029 * t - 0.0001537 * t * t));
    let l0 = norm360(280.46646 + 36000.76983 * t + 0.0003032 * t * t);
    let e = 0.016708634 - 0.000042037 * t;
    let c = (1.914602 - 0.004817 * t) * m.sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
        + 0.000289 * (3.0 * m).sin();
    let sun_lon = norm360(l0 + c);
    let r = (1.000001018 * (1.0 - e * e)) / (1.0 + e * (m + deg2rad(c)).cos());
    let earth_lon = deg2rad(norm360(sun_lon + 180.0));
    (sun_lon, r * earth_lon.cos(), r * earth_lon.sin(), 0.0)
}

fn moon_tropical_lon(d: f64) -> f64 {
    let t = d / 36525.0;
    let lp = norm360(218.3164477 + 481267.88123421 * t - 0.0015786 * t * t);
    let d_elong = deg2rad(norm360(297.8501921 + 445267.1114034 * t));
    let m = deg2rad(norm360(357.5291092 + 35999.0502909 * t));
    let mp = deg2rad(norm360(134.9633964 + 477198.8675055 * t));
    let f = deg2rad(norm360(93.2720950 + 483202.0175233 * t));

    // Major Meeus periodic terms for lunar longitude (arcseconds -> degrees)
    let dl = 6.288774 * mp.sin()
        + 1.274027 * (2.0 * d_elong - mp).sin()
        + 0.658314 * (2.0 * d_elong).sin()
        + 0.213618 * (2.0 * mp).sin()
        - 0.185116 * m.sin()
        - 0.114332 * (2.0 * f).sin()
        + 0.058793 * (2.0 * d_elong - 2.0 * mp).sin()
        + 0.057066 * (2.0 * d_elong - m - mp).sin()
        + 0.053322 * (2.0 * d_elong + mp).sin()
        + 0.045758 * (2.0 * d_elong - m).sin()
        - 0.040923 * (m - mp).sin()
        - 0.034720 * d_elong.sin()
        - 0.030383 * (m + mp).sin()
        + 0.015327 * (2.0 * d_elong - 2.0 * f).sin()
        - 0.012528 * (mp + 2.0 * f).sin()
        + 0.010980 * (mp - 2.0 * f).sin();
    norm360(lp + dl)
}

fn rahu_tropical_lon(d: f64, true_node: bool) -> f64 {
    let t = d / 36525.0;
    let mean = norm360(125.0445479 - 1934.1362891 * t + 0.0020754 * t * t);
    if !true_node {
        return mean;
    }
    let d_elong = deg2rad(norm360(297.8501921 + 445267.1114034 * t));
    let m = deg2rad(norm360(357.5291092 + 35999.0502909 * t));
    let mp = deg2rad(norm360(134.9633964 + 477198.8675055 * t));
    let f = deg2rad(norm360(93.2720950 + 483202.0175233 * t));
    let corr = -1.4979 * (2.0 * (d_elong - f)).sin()
        - 0.1500 * m.sin()
        - 0.1226 * (2.0 * d_elong).sin()
        + 0.1176 * (2.0 * f).sin()
        - 0.0801 * (2.0 * (mp - f)).sin();
    norm360(mean + corr)
}

fn planet_tropical_lon(p: Planet, d: f64, true_node: bool) -> f64 {
    if p == Planet::Sun {
        return sun_earth_xyz(d).0;
    }
    if p == Planet::Moon {
        return moon_tropical_lon(d);
    }
    if p == Planet::Rahu {
        return rahu_tropical_lon(d, true_node);
    }
    if p == Planet::Ketu {
        return norm360(rahu_tropical_lon(d, true_node) + 180.0);
    }
    let (_, ex, ey, _ez) = sun_earth_xyz(d);
    let el = match p {
        Planet::Mercury => OrbitalElements {
            l0: 252.250906, l1: 4.09233445,
            e0: 0.20563175, e1: 0.000020407,
            w0: 77.456119, w1: 1.5564776,
            o0: 48.330893, o1: 1.1861883,
            i0: 7.004986, i1: 0.0018215,
            a: 0.38709831,
        },
        Planet::Venus => OrbitalElements {
            l0: 181.979801, l1: 1.60213034,
            e0: 0.00677192, e1: -0.000047765,
            w0: 131.563703, w1: 1.4022288,
            o0: 76.679920, o1: 0.9011206,
            i0: 3.394662, i1: 0.0010037,
            a: 0.72332982,
        },
        Planet::Mars => OrbitalElements {
            l0: 355.433000, l1: 0.52403295,
            e0: 0.09340065, e1: 0.000090484,
            w0: 336.060234, w1: 1.8410449,
            o0: 49.558093, o1: 0.7720959,
            i0: 1.849726, i1: -0.0006011,
            a: 1.52367934,
        },
        Planet::Jupiter => OrbitalElements {
            l0: 34.351519, l1: 0.08309121,
            e0: 0.04849793, e1: 0.000163225,
            w0: 14.331207, w1: 1.6126352,
            o0: 100.464407, o1: 1.0209774,
            i0: 1.303267, i1: -0.0054965,
            a: 5.20260321,
        },
        Planet::Saturn => OrbitalElements {
            l0: 50.077444, l1: 0.03345965,
            e0: 0.05554814, e1: -0.000346641,
            w0: 93.057237, w1: 1.9637613,
            o0: 113.665503, o1: 0.8770880,
            i0: 2.488879, i1: -0.0037362,
            a: 9.55490919,
        },
        _ => unreachable!(),
    };
    let (px, py, _pz) = helio_xyz(el, d);
    let gx = px - ex;
    let gy = py - ey;
    norm360(rad2deg(gy.atan2(gx)))
}

pub fn ascendant_tropical(jd_ut: f64, lat_deg: f64, lon_deg: f64) -> f64 {
    let t = (jd_ut - 2451545.0) / 36525.0;
    let gmst = norm360(
        280.46061837 + 360.98564736629 * (jd_ut - 2451545.0) + 0.000387933 * t * t,
    );
    let lst = deg2rad(norm360(gmst + lon_deg));
    let eps = deg2rad(23.439291 - 0.0130042 * t);
    let phi = deg2rad(lat_deg);
    let num = lst.cos();
    let den = -(lst.sin() * eps.cos() + phi.tan() * eps.sin());
    norm360(rad2deg(num.atan2(den)))
}

#[derive(Debug, Clone)]
pub struct PlanetPosition {
    pub planet: Planet,
    pub sidereal_lon: f64,
    pub speed: f64,
    pub retrograde: bool,
    pub combust: bool,
    pub sign: usize,
    pub deg_in_sign: f64,
    pub house: usize, // 1..=12
    pub nakshatra_idx: usize,
    pub nakshatra: &'static str,
    pub pada: u8,
    pub nakshatra_lord: Planet,
    pub dignity: &'static str,
}

#[derive(Debug, Clone)]
pub struct PanchangInfo {
    pub tithi_num: u8,
    pub tithi_name: &'static str,
    pub paksha: &'static str,
    pub vara: &'static str,
    pub nakshatra: &'static str,
    pub yoga_name: &'static str,
    pub karana_name: &'static str,
}

#[derive(Debug, Clone)]
pub struct UpagrahaPos {
    pub name: &'static str,
    pub lon: f64,
    pub sign: usize,
    pub deg_in_sign: f64,
    pub house: usize,
}

#[derive(Debug, Clone)]
pub struct ChartData {
    pub profile: BirthProfile,
    pub jd_ut: f64,
    pub ayanamsha_mode: AyanamshaType,
    pub ayanamsha: f64,
    pub house_system: HouseSystem,
    pub true_node: bool,
    pub lagna_lon: f64,
    pub lagna_sign: usize,
    pub lagna_deg_in_sign: f64,
    pub lagna_nakshatra_idx: usize,
    pub lagna_nakshatra: &'static str,
    pub lagna_pada: u8,
    pub houses: [f64; 12],
    pub planets: [PlanetPosition; 9],
    pub panchang: PanchangInfo,
    pub upagrahas: Vec<UpagrahaPos>,
}

fn combustion_orb(p: Planet, retro: bool) -> Option<f64> {
    match p {
        Planet::Moon => Some(12.0),
        Planet::Mars => Some(17.0),
        Planet::Mercury => Some(if retro { 12.0 } else { 14.0 }),
        Planet::Jupiter => Some(11.0),
        Planet::Venus => Some(if retro { 8.0 } else { 10.0 }),
        Planet::Saturn => Some(15.0),
        _ => None,
    }
}

fn compute_dignity(p: Planet, sign: usize) -> &'static str {
    if p.exaltation_sign() == Some(sign) {
        return "Exalted";
    }
    if p.debilitation_sign() == Some(sign) {
        return "Debilitated";
    }
    if p.own_signs().contains(&sign) {
        return "Own Sign";
    }
    let lord = sign_lord(sign);
    if p.natural_friends().contains(&lord) {
        "Friend"
    } else if p.natural_enemies().contains(&lord) {
        "Enemy"
    } else {
        "Neutral"
    }
}

fn compute_panchang(jd_ut: f64, sun_sid: f64, moon_sid: f64, moon_nak: &'static str) -> PanchangInfo {
    const TITHIS: [&str; 15] = [
        "Pratipada", "Dwitiya", "Tritiya", "Chaturthi", "Panchami",
        "Shashthi", "Saptami", "Ashtami", "Navami", "Dashami",
        "Ekadashi", "Dwadashi", "Trayodashi", "Chaturdashi", "Purnima/Amavasya",
    ];
    const YOGAS: [&str; 27] = [
        "Vishkumbha", "Priti", "Ayushman", "Saubhagya", "Shobhana", "Atiganda",
        "Sukarma", "Dhriti", "Shula", "Ganda", "Vriddhi", "Dhruva",
        "Vyaghata", "Harshana", "Vajra", "Siddhi", "Vyatipata", "Variyan",
        "Parigha", "Shiva", "Siddha", "Sadhya", "Shubha", "Shukla",
        "Brahma", "Indra", "Vaidhriti",
    ];
    const VARAS: [&str; 7] = [
        "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
    ];
    const KARANAS_MOV: [&str; 7] = [
        "Bava", "Balava", "Kaulava", "Taitila", "Garaja", "Vanija", "Vishti (Bhadra)",
    ];
    let diff = norm360(moon_sid - sun_sid);
    let tithi_idx = (diff / 12.0).floor() as usize % 30;
    let paksha = if tithi_idx < 15 { "Shukla" } else { "Krishna" };
    let tithi_name = if tithi_idx == 14 {
        "Purnima"
    } else if tithi_idx == 29 {
        "Amavasya"
    } else {
        TITHIS[tithi_idx % 15]
    };
    let dow = ((jd_ut + 0.5).floor() as i64).rem_euclid(7) as usize;
    let yoga_idx = (norm360(sun_sid + moon_sid) / (360.0 / 27.0)).floor() as usize % 27;
    let karana_idx = (diff / 6.0).floor() as usize % 60;
    let karana_name = match karana_idx {
        0 => "Kimstughna",
        57 => "Shakuni",
        58 => "Chatushpada",
        59 => "Naga",
        k => KARANAS_MOV[(k - 1) % 7],
    };

    PanchangInfo {
        tithi_num: (tithi_idx % 15 + 1) as u8,
        tithi_name,
        paksha,
        vara: VARAS[dow],
        nakshatra: moon_nak,
        yoga_name: YOGAS[yoga_idx],
        karana_name,
    }
}

fn compute_upagrahas(sun_lon: f64, lagna_lon: f64, lagna_sign: usize) -> Vec<UpagrahaPos> {
    let dhuma = norm360(sun_lon + 133.333333);
    let vyatipata = norm360(360.0 - dhuma);
    let parivesha = norm360(vyatipata + 180.0);
    let indrachapa = norm360(360.0 - parivesha);
    let upaketu = norm360(indrachapa + 16.666667);
    let gulika = norm360(lagna_lon + 90.0);
    let mandi = norm360(gulika + 8.0);
    let yamaganda = norm360(sun_lon + 210.0);
    [
        ("Dhuma", dhuma),
        ("Vyatipata", vyatipata),
        ("Parivesha", parivesha),
        ("Indrachapa", indrachapa),
        ("Upaketu", upaketu),
        ("Gulika", gulika),
        ("Mandi", mandi),
        ("Yamaganda", yamaganda),
    ]
    .into_iter()
    .map(|(name, lon)| {
        let sign = (lon / 30.0).floor() as usize % 12;
        UpagrahaPos {
            name,
            lon,
            sign,
            deg_in_sign: lon % 30.0,
            house: ((sign + 12 - lagna_sign) % 12) + 1,
        }
    })
    .collect()
}

pub fn calculate_chart(
    profile: &BirthProfile,
    ayanamsha_mode: AyanamshaType,
    true_node: bool,
    house_system: HouseSystem,
) -> ChartData {
    let local_hour = profile.hour as f64 + profile.minute as f64 / 60.0 + profile.second as f64 / 3600.0;
    let ut_hour = local_hour - profile.tz_offset_hours;
    let jd_ut = julian_day_ut(profile.year, profile.month, profile.day, ut_hour);
    let d = jd_ut - 2451545.0;
    let ayanamsha = ayanamsha_degrees(jd_ut, ayanamsha_mode);

    let lagna_trop = ascendant_tropical(jd_ut, profile.latitude, profile.longitude);
    let lagna_lon = norm360(lagna_trop - ayanamsha);
    let lagna_sign = (lagna_lon / 30.0).floor() as usize % 12;
    let lagna_deg_in_sign = lagna_lon % 30.0;
    let (lagna_nakshatra_idx, lagna_nakshatra, lagna_pada, _) = nakshatra_info(lagna_lon);

    let mut houses = [0.0f64; 12];
    for h in 0..12 {
        houses[h] = match house_system {
            HouseSystem::WholeSign => ((lagna_sign + h) % 12) as f64 * 30.0,
            HouseSystem::EqualHouse => norm360(lagna_lon + h as f64 * 30.0),
        };
    }

    let sun_sid = norm360(planet_tropical_lon(Planet::Sun, d, true_node) - ayanamsha);
    let mut positions: Vec<PlanetPosition> = Vec::with_capacity(9);
    for p in Planet::ALL {
        let lon_now = norm360(planet_tropical_lon(p, d, true_node) - ayanamsha);
        let lon_prev = norm360(planet_tropical_lon(p, d - 0.5, true_node) - ayanamsha);
        let lon_next = norm360(planet_tropical_lon(p, d + 0.5, true_node) - ayanamsha);
        let speed = norm180(lon_next - lon_prev);
        let retrograde = matches!(p, Planet::Rahu | Planet::Ketu) || speed < 0.0;
        let _ = lon_now;
        let dist_sun = norm180(lon_now - sun_sid).abs();
        let combust = combustion_orb(p, retrograde).is_some_and(|orb| dist_sun <= orb);
        let sign = (lon_now / 30.0).floor() as usize % 12;
        let deg_in_sign = lon_now % 30.0;
        let house = match house_system {
            HouseSystem::WholeSign => ((sign + 12 - lagna_sign) % 12) + 1,
            HouseSystem::EqualHouse => {
                let diff = norm360(lon_now - lagna_lon);
                ((diff / 30.0).floor() as usize % 12) + 1
            }
        };
        let (nakshatra_idx, nakshatra, pada, nakshatra_lord) = nakshatra_info(lon_now);
        positions.push(PlanetPosition {
            planet: p,
            sidereal_lon: lon_now,
            speed,
            retrograde,
            combust,
            sign,
            deg_in_sign,
            house,
            nakshatra_idx,
            nakshatra,
            pada,
            nakshatra_lord,
            dignity: compute_dignity(p, sign),
        });
    }
    let planets: [PlanetPosition; 9] = positions.try_into().expect("9 planets");
    let panchang = compute_panchang(
        jd_ut,
        planets[Planet::Sun.index()].sidereal_lon,
        planets[Planet::Moon.index()].sidereal_lon,
        planets[Planet::Moon.index()].nakshatra,
    );
    let upagrahas = compute_upagrahas(planets[0].sidereal_lon, lagna_lon, lagna_sign);

    ChartData {
        profile: profile.clone(),
        jd_ut,
        ayanamsha_mode,
        ayanamsha,
        house_system,
        true_node,
        lagna_lon,
        lagna_sign,
        lagna_deg_in_sign,
        lagna_nakshatra_idx,
        lagna_nakshatra,
        lagna_pada,
        houses,
        planets,
        panchang,
        upagrahas,
    }
}

/// Computes the sign (0..11) for any of the 16 Shodashvarga divisional charts.
pub fn varga_sign(sidereal_lon: f64, div: u8) -> usize {
    let lon = norm360(sidereal_lon);
    let sign = (lon / 30.0).floor() as usize % 12;
    let deg = lon % 30.0;
    let is_odd = sign % 2 == 0; // Aries=0 is odd sign (1st)
    match div {
        1 => sign,
        2 => {
            // Hora: Odd (0-15 Sun/Leo=4, 15-30 Moon/Cancer=3), Even reversed
            if is_odd {
                if deg < 15.0 { 4 } else { 3 }
            } else if deg < 15.0 {
                3
            } else {
                4
            }
        }
        3 => {
            let part = (deg / 10.0).floor() as usize;
            (sign + part * 4) % 12
        }
        4 => {
            let part = (deg / 7.5).floor() as usize;
            (sign + part * 3) % 12
        }
        7 => {
            let part = (deg / (30.0 / 7.0)).floor() as usize;
            let start = if is_odd { sign } else { (sign + 6) % 12 };
            (start + part) % 12
        }
        9 => {
            // Navamsa
            let nav_idx = (lon / (30.0 / 9.0)).floor() as usize;
            nav_idx % 12
        }
        10 => {
            let part = (deg / 3.0).floor() as usize;
            let start = if is_odd { sign } else { (sign + 8) % 12 };
            (start + part) % 12
        }
        12 => {
            let part = (deg / 2.5).floor() as usize;
            (sign + part) % 12
        }
        16 => {
            let part = (deg / (30.0 / 16.0)).floor() as usize;
            let start = match sign % 3 {
                0 => 0,
                1 => 4,
                _ => 8,
            };
            (start + part) % 12
        }
        20 => {
            let part = (deg / 1.5).floor() as usize;
            let start = match sign % 3 {
                0 => 0,
                1 => 8,
                _ => 4,
            };
            (start + part) % 12
        }
        24 => {
            let part = (deg / 1.25).floor() as usize;
            let start = if is_odd { 4 } else { 3 };
            (start + part) % 12
        }
        27 => {
            let part = (deg / (30.0 / 27.0)).floor() as usize;
            let start = match sign % 4 {
                0 => 0,
                1 => 3,
                2 => 6,
                _ => 9,
            };
            (start + part) % 12
        }
        30 => {
            if is_odd {
                if deg < 5.0 { 0 }
                else if deg < 10.0 { 10 }
                else if deg < 18.0 { 8 }
                else if deg < 25.0 { 2 }
                else { 6 }
            } else if deg < 5.0 { 1 }
            else if deg < 12.0 { 5 }
            else if deg < 20.0 { 11 }
            else if deg < 25.0 { 9 }
            else { 7 }
        }
        40 => {
            let part = (deg / 0.75).floor() as usize;
            let start = if is_odd { 0 } else { 6 };
            (start + part) % 12
        }
        45 => {
            let part = (deg / (30.0 / 45.0)).floor() as usize;
            let start = match sign % 3 {
                0 => 0,
                1 => 4,
                _ => 8,
            };
            (start + part) % 12
        }
        60 => {
            let part = (deg / 0.5).floor() as usize;
            (sign + part) % 12
        }
        _ => sign,
    }
}

pub const SHODASHVARGA_DEFS: &[(u8, &str, &str)] = &[
    (1, "D1 Rasi", "Body, Life Overview"),
    (2, "D2 Hora", "Wealth & Prosperity"),
    (3, "D3 Drekkana", "Siblings & Courage"),
    (4, "D4 Chaturthamsa", "Property & Fortune"),
    (7, "D7 Saptamsa", "Children & Progeny"),
    (9, "D9 Navamsa", "Marriage, Dharma, Strength"),
    (10, "D10 Dasamsa", "Career & Profession"),
    (12, "D12 Dwadasamsa", "Parents & Lineage"),
    (16, "D16 Shodasamsa", "Vehicles & Comforts"),
    (20, "D20 Vimsamsa", "Spiritual Progress"),
    (24, "D24 Chaturvimsamsa", "Education & Learning"),
    (27, "D27 Bhamsa", "Physical Strength"),
    (30, "D30 Trimsamsa", "Misfortunes & Evils"),
    (40, "D40 Khavedamsa", "Auspicious Effects"),
    (45, "D45 Akshavedamsa", "General Indications"),
    (60, "D60 Shastiamsa", "Past Karma & Precision"),
];

pub fn chart_to_varga_signs(chart: &ChartData, div: u8) -> (usize, [usize; 9]) {
    let lagna = varga_sign(chart.lagna_lon, div);
    let mut ps = [0usize; 9];
    for i in 0..9 {
        ps[i] = varga_sign(chart.planets[i].sidereal_lon, div);
    }
    (lagna, ps)
}
