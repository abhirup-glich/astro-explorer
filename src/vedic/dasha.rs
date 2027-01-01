use crate::astro::{
    nakshatra_info, norm360, ChartData, Planet, VIMSHOTTARI_ORDER, VIMSHOTTARI_YEARS,
};
use chrono::{Duration, NaiveDate};

#[derive(Debug, Clone)]
pub struct DashaPeriod {
    pub lord: Planet,
    pub label: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub years: f64,
    pub sub: Vec<DashaPeriod>,
}

fn add_years(date: NaiveDate, years: f64) -> NaiveDate {
    let days = (years * 365.2425).round() as i64;
    date + Duration::days(days)
}

fn birth_date(chart: &ChartData) -> NaiveDate {
    NaiveDate::from_ymd_opt(chart.profile.year, chart.profile.month, chart.profile.day)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2000, 1, 1).unwrap())
}

pub fn vimshottari_dashas(chart: &ChartData, scale: f64) -> Vec<DashaPeriod> {
    // scale = 1.0 for Vimshottari (120y), 80.0/120.0 for Tribhagi (80y)
    let moon_lon = norm360(chart.planets[Planet::Moon.index()].sidereal_lon);
    let span = 360.0 / 27.0;
    let nak_idx = (moon_lon / span).floor() as usize % 27;
    let frac_elapsed = (moon_lon - nak_idx as f64 * span) / span;
    let frac_remain = (1.0 - frac_elapsed).clamp(0.0, 1.0);
    let start_idx = nak_idx % 9;

    let mut cur = birth_date(chart);
    let mut mahas = Vec::with_capacity(9);

    for k in 0..9 {
        let idx = (start_idx + k) % 9;
        let lord = VIMSHOTTARI_ORDER[idx];
        let full_years = VIMSHOTTARI_YEARS[idx] * scale;
        let actual_years = if k == 0 { full_years * frac_remain } else { full_years };
        let m_start = cur;
        let m_end = add_years(m_start, actual_years);

        // Antardashas (skip elapsed portion for birth Mahadasha display alignment)
        let mut a_cur = m_start;
        let mut antars = Vec::with_capacity(9);
        let total_scale = 120.0 * scale;
        for j in 0..9 {
            let a_idx = (idx + j) % 9;
            let a_lord = VIMSHOTTARI_ORDER[a_idx];
            let a_full = full_years * (VIMSHOTTARI_YEARS[a_idx] * scale) / total_scale;
            let a_dur = if k == 0 { a_full * frac_remain } else { a_full };
            let a_end = add_years(a_cur, a_dur);

            // Pratyantardashas
            let mut p_cur = a_cur;
            let mut prats = Vec::with_capacity(9);
            for m in 0..9 {
                let p_idx = (a_idx + m) % 9;
                let p_lord = VIMSHOTTARI_ORDER[p_idx];
                let p_dur = a_dur * (VIMSHOTTARI_YEARS[p_idx] * scale) / total_scale;
                let p_end = add_years(p_cur, p_dur);
                prats.push(DashaPeriod {
                    lord: p_lord,
                    label: format!("{:?} - {:?} - {:?}", lord, a_lord, p_lord),
                    start: p_cur,
                    end: p_end,
                    years: p_dur,
                    sub: Vec::new(),
                });
                p_cur = p_end;
            }

            antars.push(DashaPeriod {
                lord: a_lord,
                label: format!("{:?} - {:?}", lord, a_lord),
                start: a_cur,
                end: a_end,
                years: a_dur,
                sub: prats,
            });
            a_cur = a_end;
        }

        mahas.push(DashaPeriod {
            lord,
            label: format!("{:?}", lord),
            start: m_start,
            end: m_end,
            years: actual_years,
            sub: antars,
        });
        cur = m_end;
    }

    mahas
}

#[derive(Debug, Clone)]
pub struct YoginiPeriod {
    pub name: &'static str,
    pub lord: &'static str,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub years: f64,
}

const YOGINIS: [(&str, &str, f64); 8] = [
    ("Mangala", "Moon", 1.0),
    ("Pingala", "Sun", 2.0),
    ("Dhanya", "Jupiter", 3.0),
    ("Bhramari", "Mars", 4.0),
    ("Bhadrika", "Mercury", 5.0),
    ("Ulka", "Saturn", 6.0),
    ("Siddha", "Venus", 7.0),
    ("Sankata", "Rahu", 8.0),
];

pub fn yogini_dashas(chart: &ChartData) -> Vec<YoginiPeriod> {
    let moon_lon = norm360(chart.planets[Planet::Moon.index()].sidereal_lon);
    let (nak_idx, _, _, _) = nakshatra_info(moon_lon);
    let span = 360.0 / 27.0;
    let frac_elapsed = (moon_lon - nak_idx as f64 * span) / span;
    let frac_remain = (1.0 - frac_elapsed).clamp(0.0, 1.0);
    let start_idx = (nak_idx + 3) % 8;

    let mut cur = birth_date(chart);
    let mut out = Vec::new();
    for k in 0..16 {
        let (name, lord, full_y) = YOGINIS[(start_idx + k) % 8];
        let dur = if k == 0 { full_y * frac_remain } else { full_y };
        let end = add_years(cur, dur);
        out.push(YoginiPeriod { name, lord, start: cur, end, years: dur });
        cur = end;
    }
    out
}

#[derive(Debug, Clone)]
pub struct SadeSatiPhase {
    pub phase: &'static str,
    pub saturn_sign: usize,
    pub description: &'static str,
}

pub fn sade_sati_status(natal_moon_sign: usize, transit_saturn_sign: usize) -> Option<SadeSatiPhase> {
    let rel = (transit_saturn_sign + 12 - natal_moon_sign) % 12;
    match rel {
        11 => Some(SadeSatiPhase {
            phase: "Rising (1st Phase)",
            saturn_sign: transit_saturn_sign,
            description: "Saturn transits the 12th house from natal Moon. Focus on finances, sleep, and preparation.",
        }),
        0 => Some(SadeSatiPhase {
            phase: "Peak (2nd Phase)",
            saturn_sign: transit_saturn_sign,
            description: "Saturn transits directly over natal Moon (Janma Shani). Period of transformation, discipline, and patience.",
        }),
        1 => Some(SadeSatiPhase {
            phase: "Setting (3rd Phase)",
            saturn_sign: transit_saturn_sign,
            description: "Saturn transits the 2nd house from natal Moon. Gradual relief, family and speech responsibility.",
        }),
        _ => None,
    }
}
