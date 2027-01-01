use crate::astro::{
    nakshatra_info, norm360, sign_lord, ChartData, Planet, VIMSHOTTARI_ORDER, VIMSHOTTARI_YEARS,
};

/// Classical Parashara Bhinnashtakavarga benefic house offsets (1..=12) from each contributor.
/// Contributor order: Sun(0), Moon(1), Mars(2), Mercury(3), Jupiter(4), Venus(5), Saturn(6), Lagna(7)
fn bav_houses(target: Planet, contributor: usize) -> &'static [usize] {
    match (target, contributor) {
        // Sun
        (Planet::Sun, 0) => &[1, 2, 4, 7, 8, 9, 10, 11],
        (Planet::Sun, 1) => &[3, 6, 10, 11],
        (Planet::Sun, 2) => &[1, 2, 4, 7, 8, 9, 10, 11],
        (Planet::Sun, 3) => &[3, 5, 6, 9, 10, 11, 12],
        (Planet::Sun, 4) => &[5, 6, 9, 11],
        (Planet::Sun, 5) => &[6, 7, 12],
        (Planet::Sun, 6) => &[1, 2, 4, 7, 8, 9, 10, 11],
        (Planet::Sun, 7) => &[3, 4, 6, 10, 11, 12],
        // Moon
        (Planet::Moon, 0) => &[3, 6, 7, 8, 10, 11],
        (Planet::Moon, 1) => &[1, 3, 6, 7, 10, 11],
        (Planet::Moon, 2) => &[2, 3, 5, 6, 9, 10, 11],
        (Planet::Moon, 3) => &[1, 3, 4, 5, 7, 8, 10, 11],
        (Planet::Moon, 4) => &[1, 4, 7, 8, 10, 11, 12],
        (Planet::Moon, 5) => &[3, 4, 5, 7, 9, 10, 11],
        (Planet::Moon, 6) => &[3, 5, 6, 11],
        (Planet::Moon, 7) => &[3, 6, 10, 11],
        // Mars
        (Planet::Mars, 0) => &[3, 5, 6, 10, 11],
        (Planet::Mars, 1) => &[3, 6, 11],
        (Planet::Mars, 2) => &[1, 2, 4, 7, 8, 10, 11],
        (Planet::Mars, 3) => &[3, 5, 6, 11],
        (Planet::Mars, 4) => &[6, 10, 11, 12],
        (Planet::Mars, 5) => &[6, 8, 11, 12],
        (Planet::Mars, 6) => &[1, 4, 7, 8, 9, 10, 11],
        (Planet::Mars, 7) => &[1, 3, 6, 10, 11],
        // Mercury
        (Planet::Mercury, 0) => &[5, 6, 9, 11, 12],
        (Planet::Mercury, 1) => &[2, 4, 6, 8, 10, 11],
        (Planet::Mercury, 2) => &[1, 2, 4, 7, 8, 9, 10, 11],
        (Planet::Mercury, 3) => &[1, 3, 5, 6, 9, 10, 11, 12],
        (Planet::Mercury, 4) => &[6, 8, 11, 12],
        (Planet::Mercury, 5) => &[1, 2, 3, 4, 5, 8, 9, 11],
        (Planet::Mercury, 6) => &[1, 2, 4, 7, 8, 9, 10, 11],
        (Planet::Mercury, 7) => &[1, 2, 4, 6, 8, 10, 11],
        // Jupiter
        (Planet::Jupiter, 0) => &[1, 2, 3, 4, 7, 8, 9, 10, 11],
        (Planet::Jupiter, 1) => &[2, 5, 7, 9, 11],
        (Planet::Jupiter, 2) => &[1, 2, 4, 7, 8, 10, 11],
        (Planet::Jupiter, 3) => &[1, 2, 4, 5, 6, 9, 10, 11],
        (Planet::Jupiter, 4) => &[1, 2, 3, 4, 7, 8, 10, 11],
        (Planet::Jupiter, 5) => &[2, 5, 6, 9, 10, 11],
        (Planet::Jupiter, 6) => &[3, 5, 6, 12],
        (Planet::Jupiter, 7) => &[1, 2, 4, 5, 6, 7, 9, 10, 11],
        // Venus
        (Planet::Venus, 0) => &[8, 11, 12],
        (Planet::Venus, 1) => &[1, 2, 3, 4, 5, 8, 9, 11, 12],
        (Planet::Venus, 2) => &[3, 5, 6, 9, 11, 12],
        (Planet::Venus, 3) => &[3, 5, 6, 9, 11],
        (Planet::Venus, 4) => &[5, 8, 9, 10, 11],
        (Planet::Venus, 5) => &[1, 2, 3, 4, 5, 8, 9, 10, 11],
        (Planet::Venus, 6) => &[3, 4, 5, 8, 9, 10, 11],
        (Planet::Venus, 7) => &[1, 2, 3, 4, 5, 8, 9, 11],
        // Saturn
        (Planet::Saturn, 0) => &[1, 2, 4, 7, 8, 10, 11],
        (Planet::Saturn, 1) => &[3, 6, 11],
        (Planet::Saturn, 2) => &[3, 5, 6, 10, 11, 12],
        (Planet::Saturn, 3) => &[6, 8, 9, 10, 11, 12],
        (Planet::Saturn, 4) => &[5, 6, 11, 12],
        (Planet::Saturn, 5) => &[6, 11, 12],
        (Planet::Saturn, 6) => &[3, 5, 6, 11],
        (Planet::Saturn, 7) => &[1, 3, 4, 6, 10, 11],
        _ => &[],
    }
}

#[derive(Debug, Clone)]
pub struct Ashtakavarga {
    /// bhinna[planet_idx 0..7][sign 0..12]
    pub bhinna: [[u8; 12]; 7],
    /// sarva[sign 0..12]
    pub sarva: [u8; 12],
}

pub fn compute_ashtakavarga(chart: &ChartData) -> Ashtakavarga {
    let mut bhinna = [[0u8; 12]; 7];
    let mut sarva = [0u8; 12];
    let ref_signs: [usize; 8] = [
        chart.planets[0].sign,
        chart.planets[1].sign,
        chart.planets[2].sign,
        chart.planets[3].sign,
        chart.planets[4].sign,
        chart.planets[5].sign,
        chart.planets[6].sign,
        chart.lagna_sign,
    ];
    for (pi, &p) in Planet::SEVEN.iter().enumerate() {
        for (ci, &ref_sign) in ref_signs.iter().enumerate() {
            for &h in bav_houses(p, ci) {
                let s = (ref_sign + h - 1) % 12;
                bhinna[pi][s] += 1;
            }
        }
        for s in 0..12 {
            sarva[s] += bhinna[pi][s];
        }
    }
    Ashtakavarga { bhinna, sarva }
}

#[derive(Debug, Clone)]
pub struct ShadbalaRow {
    pub planet: Planet,
    pub sthana: f64,
    pub dig: f64,
    pub kala: f64,
    pub chesta: f64,
    pub naisargika: f64,
    pub drik: f64,
    pub total_virupas: f64,
    pub total_rupas: f64,
    pub min_required_rupas: f64,
    pub status: &'static str,
}

pub fn compute_shadbala(chart: &ChartData) -> Vec<ShadbalaRow> {
    let naisargika_vals = [60.0, 51.43, 17.14, 25.70, 34.28, 42.85, 8.57];
    let min_req = [5.0, 6.0, 5.0, 7.0, 6.5, 5.5, 5.0];
    let dig_strong_house = [10.0, 4.0, 10.0, 1.0, 1.0, 4.0, 7.0]; // strong house

    Planet::SEVEN
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let pp = &chart.planets[p.index()];
            let ex_deg = match p {
                Planet::Sun => 10.0,
                Planet::Moon => 33.0,
                Planet::Mars => 298.0,
                Planet::Mercury => 165.0,
                Planet::Jupiter => 95.0,
                Planet::Venus => 357.0,
                Planet::Saturn => 200.0,
                _ => 0.0,
            };
            let dist = ((pp.sidereal_lon - ex_deg).abs() % 360.0).min(360.0 - ((pp.sidereal_lon - ex_deg).abs() % 360.0));
            let uchcha = (180.0 - dist) / 3.0; // 0..60 virupas
            let base_dignity = match pp.dignity {
                "Exalted" => 55.0,
                "Own Sign" => 45.0,
                "Friend" => 32.0,
                "Neutral" => 22.0,
                "Enemy" => 12.0,
                "Debilitated" => 5.0,
                _ => 20.0,
            };
            let sthana = uchcha + base_dignity + 65.0;

            let strong_h = dig_strong_house[i];
            let h_diff = ((pp.house as f64 - strong_h).abs()).min(12.0 - (pp.house as f64 - strong_h).abs());
            let dig = (60.0 - h_diff * 10.0).max(0.0);

            let hour_f = chart.profile.hour as f64;
            let is_day = (6.0..18.0).contains(&hour_f);
            let kala = match (p, is_day) {
                (Planet::Sun | Planet::Jupiter | Planet::Venus, true) => 95.0,
                (Planet::Moon | Planet::Mars | Planet::Saturn, false) => 95.0,
                (Planet::Mercury, _) => 90.0,
                _ => 55.0,
            };

            let chesta = if pp.retrograde { 55.0 } else { 25.0 + (pp.speed.abs().min(1.5) * 18.0) };
            let naisargika = naisargika_vals[i];
            let drik = if [1, 4, 5, 7, 9, 10, 11].contains(&pp.house) { 28.0 } else { 14.0 };
            let total_virupas = sthana + dig + kala + chesta + naisargika + drik;
            let total_rupas = total_virupas / 60.0;
            let status = if total_rupas >= min_req[i] { "Strong" } else { "Weak" };

            ShadbalaRow {
                planet: p,
                sthana,
                dig,
                kala,
                chesta,
                naisargika,
                drik,
                total_virupas,
                total_rupas,
                min_required_rupas: min_req[i],
                status,
            }
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct JaiminiKaraka {
    pub title: &'static str,
    pub code: &'static str,
    pub planet: Planet,
    pub deg_in_sign: f64,
    pub sign: usize,
}

#[derive(Debug, Clone)]
pub struct JaiminiData {
    pub karakas: Vec<JaiminiKaraka>,
    pub arudha_lagna_sign: usize,
    pub upapada_lagna_sign: usize,
    pub karakamsha_sign: usize,
}

fn arudha_pada(house_sign: usize, lord_sign: usize) -> usize {
    let diff = (lord_sign + 12 - house_sign) % 12;
    let mut pada = (lord_sign + diff) % 12;
    if pada == house_sign || pada == (house_sign + 6) % 12 {
        pada = (pada + 9) % 12; // 10th from itself exception
    }
    pada
}

pub fn compute_jaimini(chart: &ChartData) -> JaiminiData {
    let mut list: Vec<(Planet, f64, usize)> = Planet::SEVEN
        .iter()
        .map(|&p| {
            let pp = &chart.planets[p.index()];
            (p, pp.deg_in_sign, pp.sign)
        })
        .collect();
    list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    const LABELS: [(&str, &str); 7] = [
        ("Atmakaraka (Soul)", "AK"),
        ("Amatyakaraka (Career)", "AmK"),
        ("Bhratrukaraka (Siblings)", "BK"),
        ("Matrukaraka (Mother)", "MK"),
        ("Putrakaraka (Children)", "PK"),
        ("Gnatikaraka (Obstacles)", "GK"),
        ("Darakaraka (Spouse)", "DK"),
    ];
    let karakas: Vec<JaiminiKaraka> = list
        .iter()
        .enumerate()
        .map(|(i, &(planet, deg_in_sign, sign))| JaiminiKaraka {
            title: LABELS[i].0,
            code: LABELS[i].1,
            planet,
            deg_in_sign,
            sign,
        })
        .collect();

    let lagna_lord = sign_lord(chart.lagna_sign);
    let al = arudha_pada(chart.lagna_sign, chart.planets[lagna_lord.index()].sign);
    let h12_sign = (chart.lagna_sign + 11) % 12;
    let h12_lord = sign_lord(h12_sign);
    let ul = arudha_pada(h12_sign, chart.planets[h12_lord.index()].sign);
    let ak_lon = chart.planets[karakas[0].planet.index()].sidereal_lon;
    let karakamsha_sign = crate::astro::varga_sign(ak_lon, 9);

    JaiminiData {
        karakas,
        arudha_lagna_sign: al,
        upapada_lagna_sign: ul,
        karakamsha_sign,
    }
}

#[derive(Debug, Clone)]
pub struct KpRow {
    pub label: String,
    pub lon: f64,
    pub sign_lord: Planet,
    pub star_lord: Planet,
    pub sub_lord: Planet,
}

fn kp_sub_lord(sidereal_lon: f64) -> (Planet, Planet, Planet) {
    let lon = norm360(sidereal_lon);
    let sign = (lon / 30.0).floor() as usize % 12;
    let s_lord = sign_lord(sign);
    let (nak_idx, _, _, star_lord) = nakshatra_info(lon);
    let span = 360.0 / 27.0;
    let within = lon - nak_idx as f64 * span;
    let frac = within / span; // 0..1 inside nakshatra
    let start_idx = nak_idx % 9;
    let mut acc = 0.0;
    let mut sub = star_lord;
    for k in 0..9 {
        let idx = (start_idx + k) % 9;
        let portion = VIMSHOTTARI_YEARS[idx] / 120.0;
        acc += portion;
        if frac <= acc + 1e-9 {
            sub = VIMSHOTTARI_ORDER[idx];
            break;
        }
    }
    (s_lord, star_lord, sub)
}

pub fn compute_kp(chart: &ChartData) -> Vec<KpRow> {
    let mut rows = Vec::new();
    let (sl, stl, sub) = kp_sub_lord(chart.lagna_lon);
    rows.push(KpRow {
        label: "Lagna (Cusp 1)".into(),
        lon: chart.lagna_lon,
        sign_lord: sl,
        star_lord: stl,
        sub_lord: sub,
    });
    for p in Planet::ALL {
        let pp = &chart.planets[p.index()];
        let (sl, stl, sub) = kp_sub_lord(pp.sidereal_lon);
        rows.push(KpRow {
            label: format!("{p:?}"),
            lon: pp.sidereal_lon,
            sign_lord: sl,
            star_lord: stl,
            sub_lord: sub,
        });
    }
    rows
}

#[derive(Debug, Clone)]
pub struct VarshaphalData {
    pub age_year: i32,
    pub muntha_sign: usize,
    pub muntha_house: usize,
    pub varsha_lagna_sign: usize,
    pub year_lord: Planet,
    pub sahams: Vec<(&'static str, f64, usize)>,
}

pub fn compute_varshaphal(chart: &ChartData, target_year: i32) -> VarshaphalData {
    let age = (target_year - chart.profile.year).max(0);
    let muntha_sign = (chart.lagna_sign + age as usize) % 12;
    let varsha_lagna_sign = (chart.lagna_sign + ((age as usize) * 3) % 12) % 12;
    let muntha_house = ((muntha_sign + 12 - varsha_lagna_sign) % 12) + 1;
    let year_lord = sign_lord(muntha_sign);

    let sun = chart.planets[Planet::Sun.index()].sidereal_lon;
    let moon = chart.planets[Planet::Moon.index()].sidereal_lon;
    let jup = chart.planets[Planet::Jupiter.index()].sidereal_lon;
    let sat = chart.planets[Planet::Saturn.index()].sidereal_lon;
    let ven = chart.planets[Planet::Venus.index()].sidereal_lon;
    let mer = chart.planets[Planet::Mercury.index()].sidereal_lon;
    let mars = chart.planets[Planet::Mars.index()].sidereal_lon;
    let asc = chart.lagna_lon;

    let saham = |a: f64, b: f64| norm360(a - b + asc);
    let list = [
        ("Punya Saham (Fortune)", saham(moon, sun)),
        ("Vidya Saham (Education)", saham(sun, moon)),
        ("Yasas Saham (Fame)", saham(jup, moon)),
        ("Mitra Saham (Friends)", saham(jup, mer)),
        ("Mahatmya Saham (Greatness)", saham(mars, sun)),
        ("Asha Saham (Hope)", saham(sat, mars)),
        ("Vivaha Saham (Marriage)", saham(ven, sat)),
        ("Karma Saham (Profession)", saham(mars, mer)),
        ("Artha Saham (Wealth)", saham(jup, sat)),
    ];
    let sahams = list
        .into_iter()
        .map(|(n, lon)| (n, lon, (lon / 30.0).floor() as usize % 12))
        .collect();

    VarshaphalData {
        age_year: target_year,
        muntha_sign,
        muntha_house,
        varsha_lagna_sign,
        year_lord,
        sahams,
    }
}

pub fn compound_friendship(chart: &ChartData, a: Planet, b: Planet) -> &'static str {
    if a == b {
        return "Self";
    }
    let nat = if a.natural_friends().contains(&b) {
        1
    } else if a.natural_enemies().contains(&b) {
        -1
    } else {
        0
    };
    let sa = chart.planets[a.index()].sign;
    let sb = chart.planets[b.index()].sign;
    let diff = (sb + 12 - sa) % 12 + 1; // 1..=12
    let temp = if matches!(diff, 2 | 3 | 4 | 10 | 11 | 12) { 1 } else { -1 };
    match nat + temp {
        2 => "Best Friend",
        1 => "Friend",
        0 => "Neutral",
        -1 => "Enemy",
        _ => "Bitter Enemy",
    }
}

/// Computes KP 4-level house significators (Level A: occupant's star, B: occupant, C: lord's star, D: lord).
#[derive(Debug, Clone)]
pub struct KpSignificatorRow {
    pub house: usize,
    pub cusp_sign: usize,
    pub lord: Planet,
    pub occupants: Vec<Planet>,
    pub significators: Vec<Planet>,
}

pub fn compute_kp_significators(chart: &ChartData) -> Vec<KpSignificatorRow> {
    let mut rows = Vec::with_capacity(12);
    for h in 1..=12 {
        let sign = (chart.lagna_sign + h - 1) % 12;
        let lord = sign_lord(sign);
        let occupants: Vec<Planet> = Planet::ALL
            .iter()
            .copied()
            .filter(|&p| chart.planets[p.index()].house == h)
            .collect();
        let mut sigs: Vec<Planet> = Vec::new();
        for &p in &Planet::ALL {
            let star_lord = chart.planets[p.index()].nakshatra_lord;
            let is_occ = occupants.contains(&p);
            let star_is_occ = occupants.contains(&star_lord);
            if star_is_occ || is_occ || star_lord == lord || p == lord {
                sigs.push(p);
            }
        }
        rows.push(KpSignificatorRow {
            house: h,
            cusp_sign: sign,
            lord,
            occupants,
            significators: sigs,
        });
    }
    rows
}

/// Computes full KP 12 house cusps with Sign/Star/Sub Lords.
pub fn compute_kp_cusps(chart: &ChartData) -> Vec<KpRow> {
    (0..12)
        .map(|h| {
            let lon = chart.houses[h];
            let (sl, stl, sub) = kp_sub_lord(lon);
            KpRow {
                label: format!("House {} Cusp", h + 1),
                lon,
                sign_lord: sl,
                star_lord: stl,
                sub_lord: sub,
            }
        })
        .collect()
}
