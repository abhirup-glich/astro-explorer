use crate::astro::{sign_lord, ChartData, Planet};

#[derive(Debug, Clone)]
pub struct KootaScore {
    pub name: &'static str,
    pub max_points: f32,
    pub score: f32,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub kootas: Vec<KootaScore>,
    pub total: f32,
    pub max_total: f32,
    pub boy_manglik: bool,
    pub girl_manglik: bool,
    pub verdict: &'static str,
}

fn varna_rank(sign: usize) -> u8 {
    match sign {
        3 | 7 | 11 => 4, // Brahmin (water)
        0 | 4 | 8 => 3,  // Kshatriya (fire)
        1 | 5 | 9 => 2,  // Vaishya (earth)
        _ => 1,          // Shudra (air)
    }
}

fn vashya_group(sign: usize) -> u8 {
    match sign {
        0 | 1 | 9 => 0,  // Quadruped
        2 | 5 | 6 | 10 => 1, // Human
        3 | 11 => 2,     // Water
        4 => 3,          // Leo
        7 => 4,          // Insect
        _ => 0,
    }
}

fn gana_of_nak(nak: usize) -> u8 {
    // 0 = Deva, 1 = Manushya, 2 = Rakshasa
    const GANA: [u8; 27] = [
        0, 1, 2, 1, 0, 1, 0, 0, 2, 2, 1, 1, 0, 2, 0, 2, 0, 2, 2, 1, 1, 0, 2, 2, 1, 1, 0,
    ];
    GANA[nak % 27]
}

fn nadi_of_nak(nak: usize) -> u8 {
    // 0 = Adi, 1 = Madhya, 2 = Antya
    match nak % 6 {
        0 | 5 => 0,
        1 | 4 => 1,
        _ => 2,
    }
}

fn yoni_of_nak(nak: usize) -> u8 {
    const YONI: [u8; 27] = [
        0, 1, 2, 3, 3, 4, 5, 2, 5, 6, 6, 7, 8, 9, 8, 9, 10, 10, 4, 11, 12, 11, 13, 0, 13, 7, 1,
    ];
    YONI[nak % 27]
}

pub fn is_manglik(chart: &ChartData) -> bool {
    let h = chart.planets[Planet::Mars.index()].house;
    matches!(h, 1 | 2 | 4 | 7 | 8 | 12)
}

pub fn compute_ashtakoota(boy: &ChartData, girl: &ChartData) -> MatchResult {
    let bm = &boy.planets[Planet::Moon.index()];
    let gm = &girl.planets[Planet::Moon.index()];

    // 1. Varna (1)
    let bv = varna_rank(bm.sign);
    let gv = varna_rank(gm.sign);
    let varna = if bv >= gv { 1.0 } else { 0.0 };

    // 2. Vashya (2)
    let vashya = if vashya_group(bm.sign) == vashya_group(gm.sign) { 2.0 } else { 1.0 };

    // 3. Tara (3)
    let t_bg = ((gm.nakshatra_idx + 27 - bm.nakshatra_idx) % 27) % 9;
    let t_gb = ((bm.nakshatra_idx + 27 - gm.nakshatra_idx) % 27) % 9;
    let bad = |t: usize| matches!(t, 2 | 4 | 6);
    let tara = match (bad(t_bg), bad(t_gb)) {
        (false, false) => 3.0,
        (true, false) | (false, true) => 1.5,
        (true, true) => 0.0,
    };

    // 4. Yoni (4)
    let y1 = yoni_of_nak(bm.nakshatra_idx);
    let y2 = yoni_of_nak(gm.nakshatra_idx);
    let yoni = if y1 == y2 { 4.0 } else if (y1 + y2) % 7 == 0 { 1.0 } else { 2.0 };

    // 5. Graha Maitri (5)
    let bl = sign_lord(bm.sign);
    let gl = sign_lord(gm.sign);
    let bf = bl == gl || bl.natural_friends().contains(&gl);
    let gf = bl == gl || gl.natural_friends().contains(&bl);
    let maitri = match (bf, gf) {
        (true, true) => 5.0,
        (true, false) | (false, true) => 3.0,
        (false, false) => 0.5,
    };

    // 6. Gana (6)
    let g1 = gana_of_nak(bm.nakshatra_idx);
    let g2 = gana_of_nak(gm.nakshatra_idx);
    let gana = match (g1, g2) {
        (a, b) if a == b => 6.0,
        (0, 1) | (1, 0) => 5.0,
        (0, 2) | (2, 0) => 1.0,
        _ => 0.0,
    };

    // 7. Bhakoot (7)
    let rel = ((gm.sign + 12 - bm.sign) % 12) + 1;
    let bhakoot = if matches!(rel, 2 | 12 | 5 | 9 | 6 | 8) { 0.0 } else { 7.0 };

    // 8. Nadi (8)
    let n1 = nadi_of_nak(bm.nakshatra_idx);
    let n2 = nadi_of_nak(gm.nakshatra_idx);
    let nadi = if n1 != n2 { 8.0 } else { 0.0 };

    let kootas = vec![
        KootaScore { name: "Varna", max_points: 1.0, score: varna, note: format!("Work/Ego balance (Ranks {bv} / {gv})") },
        KootaScore { name: "Vashya", max_points: 2.0, score: vashya, note: "Mutual attraction & harmony".into() },
        KootaScore { name: "Tara", max_points: 3.0, score: tara, note: "Birth-star destiny & well-being".into() },
        KootaScore { name: "Yoni", max_points: 4.0, score: yoni, note: "Physical & instinctual compatibility".into() },
        KootaScore { name: "Graha Maitri", max_points: 5.0, score: maitri, note: format!("Moon sign lords: {bl:?} & {gl:?}") },
        KootaScore { name: "Gana", max_points: 6.0, score: gana, note: "Temperament (Deva / Manushya / Rakshasa)".into() },
        KootaScore { name: "Bhakoot", max_points: 7.0, score: bhakoot, note: format!("Moon sign axis: 1–{rel}") },
        KootaScore { name: "Nadi", max_points: 8.0, score: nadi, note: if nadi == 8.0 { "Different Nadi (Favorable)".into() } else { "Same Nadi (Nadi Dosha)".into() } },
    ];

    let total: f32 = kootas.iter().map(|k| k.score).sum();
    let verdict = if total >= 28.0 {
        "Excellent Match"
    } else if total >= 22.0 {
        "Very Good Match"
    } else if total >= 18.0 {
        "Average / Acceptable Match"
    } else {
        "Below Recommended (18+)"
    };

    MatchResult {
        kootas,
        total,
        max_total: 36.0,
        boy_manglik: is_manglik(boy),
        girl_manglik: is_manglik(girl),
        verdict,
    }
}
