use crate::astro::{sign_lord, ChartData, Planet};

#[derive(Debug, Clone)]
pub struct YogaHit {
    pub name: &'static str,
    pub category: &'static str,
    pub description: String,
    pub strength: &'static str,
}

fn in_kendra(h_from_ref: usize) -> bool {
    matches!(h_from_ref, 1 | 4 | 7 | 10)
}

fn house_from(sign_a: usize, sign_b: usize) -> usize {
    ((sign_b + 12 - sign_a) % 12) + 1
}

pub fn detect_yogas(chart: &ChartData) -> Vec<YogaHit> {
    let mut hits = Vec::new();
    let sun = &chart.planets[Planet::Sun.index()];
    let moon = &chart.planets[Planet::Moon.index()];
    let mars = &chart.planets[Planet::Mars.index()];
    let mer = &chart.planets[Planet::Mercury.index()];
    let jup = &chart.planets[Planet::Jupiter.index()];
    let ven = &chart.planets[Planet::Venus.index()];
    let sat = &chart.planets[Planet::Saturn.index()];
    let rahu = &chart.planets[Planet::Rahu.index()];
    let ketu = &chart.planets[Planet::Ketu.index()];

    // Gajakesari Yoga
    if in_kendra(house_from(moon.sign, jup.sign)) {
        hits.push(YogaHit {
            name: "Gajakesari Yoga",
            category: "Wealth & Wisdom",
            description: format!(
                "Jupiter is in a kendra (house {}) from Moon, conferring wisdom, respect, and enduring prosperity.",
                house_from(moon.sign, jup.sign)
            ),
            strength: "Strong",
        });
    }

    // Budhaditya Yoga
    if sun.sign == mer.sign {
        hits.push(YogaHit {
            name: "Budhaditya Yoga",
            category: "Intellect",
            description: format!(
                "Sun and Mercury conjoin in house {}, supporting sharp intellect, communication, and leadership.",
                sun.house
            ),
            strength: if mer.combust { "Moderate (Mercury combust)" } else { "Strong" },
        });
    }

    // Chandra-Mangal Yoga
    if moon.sign == mars.sign || house_from(moon.sign, mars.sign) == 7 {
        hits.push(YogaHit {
            name: "Chandra-Mangal Yoga",
            category: "Wealth & Drive",
            description: "Moon and Mars combine by conjunction or opposition, favoring financial initiative and boldness.".into(),
            strength: "Strong",
        });
    }

    // Pancha Mahapurusha Yogas
    let mahapurusha = [
        (mars, "Ruchaka Yoga", "Courage, command, vitality, and leadership."),
        (mer, "Bhadra Yoga", "Eloquence, analytical mastery, and commercial skill."),
        (jup, "Hamsa Yoga", "Righteousness, spirituality, wisdom, and honor."),
        (ven, "Malavya Yoga", "Artistry, charm, comforts, and harmonious relationships."),
        (sat, "Shasha Yoga", "Authority, perseverance, discipline, and organizational power."),
    ];
    for (p, name, desc) in mahapurusha {
        if in_kendra(p.house) && (p.dignity == "Exalted" || p.dignity == "Own Sign") {
            hits.push(YogaHit {
                name,
                category: "Pancha Mahapurusha",
                description: format!(
                    "{:?} is {} in kendra house {}. {}",
                    p.planet, p.dignity, p.house, desc
                ),
                strength: "Very Strong",
            });
        }
    }

    // Raja Yoga (Kendra lord + Trikona lord conjunction)
    let kendra_lords: Vec<Planet> = [1, 4, 7, 10]
        .iter()
        .map(|h| sign_lord((chart.lagna_sign + h - 1) % 12))
        .collect();
    let trikona_lords: Vec<Planet> = [1, 5, 9]
        .iter()
        .map(|h| sign_lord((chart.lagna_sign + h - 1) % 12))
        .collect();
    for &kl in &kendra_lords {
        for &tl in &trikona_lords {
            if kl != tl && chart.planets[kl.index()].sign == chart.planets[tl.index()].sign {
                hits.push(YogaHit {
                    name: "Raja Yoga",
                    category: "Power & Status",
                    description: format!(
                        "Kendra lord {kl:?} conjoins Trikona lord {tl:?} in house {}.",
                        chart.planets[kl.index()].house
                    ),
                    strength: "Strong",
                });
            }
        }
    }

    // Dhana Yoga (2nd & 11th lord link)
    let l2 = sign_lord((chart.lagna_sign + 1) % 12);
    let l11 = sign_lord((chart.lagna_sign + 10) % 12);
    if l2 != l11 && (chart.planets[l2.index()].sign == chart.planets[l11.index()].sign
        || chart.planets[l2.index()].house == 11
        || chart.planets[l11.index()].house == 2)
    {
        hits.push(YogaHit {
            name: "Dhana Yoga",
            category: "Wealth",
            description: format!(
                "Wealth houses (2nd lord {l2:?} and 11th lord {l11:?}) are connected, favoring asset growth and gains."
            ),
            strength: "Moderate–Strong",
        });
    }

    // Viparita Raja Yoga (6th, 8th, 12th lords in dusthana)
    for (src_h, name) in [(6, "Harsha Yoga"), (8, "Sarala Yoga"), (12, "Vimala Yoga")] {
        let lord = sign_lord((chart.lagna_sign + src_h - 1) % 12);
        let h = chart.planets[lord.index()].house;
        if matches!(h, 6 | 8 | 12) {
            hits.push(YogaHit {
                name,
                category: "Viparita Raja",
                description: format!("{src_h}th lord {lord:?} occupies dusthana house {h}, turning adversity into resilience."),
                strength: "Moderate",
            });
        }
    }

    // Kemadruma Yoga check
    let has_flank = Planet::SEVEN.iter().any(|&p| {
        if matches!(p, Planet::Sun | Planet::Moon) {
            return false;
        }
        let rel = house_from(moon.sign, chart.planets[p.index()].sign);
        rel == 2 || rel == 12
    });
    if !has_flank {
        hits.push(YogaHit {
            name: "Kemadruma Yoga",
            category: "Dosha / Challenge",
            description: "No classical planets occupy the 2nd or 12th house from the Moon (check cancellation via kendra planets).".into(),
            strength: "Caution",
        });
    }

    // Kala Sarpa check
    let r_lon = rahu.sidereal_lon;
    let k_lon = ketu.sidereal_lon;
    let all_arc1 = Planet::SEVEN.iter().all(|&p| {
        let lon = chart.planets[p.index()].sidereal_lon;
        let arc_rk = (k_lon - r_lon).rem_euclid(360.0);
        let arc_rp = (lon - r_lon).rem_euclid(360.0);
        arc_rp <= arc_rk
    });
    let all_arc2 = Planet::SEVEN.iter().all(|&p| {
        let lon = chart.planets[p.index()].sidereal_lon;
        let arc_kr = (r_lon - k_lon).rem_euclid(360.0);
        let arc_kp = (lon - k_lon).rem_euclid(360.0);
        arc_kp <= arc_kr
    });
    if all_arc1 || all_arc2 {
        hits.push(YogaHit {
            name: "Kala Sarpa Yoga",
            category: "Karmic / Axis",
            description: "All seven classical planets lie within one hemisphere between the Rahu–Ketu axis.".into(),
            strength: "Notable",
        });
    }

    // Lakshmi Yoga (9th lord strong in kendra/trikona)
    let l9 = sign_lord((chart.lagna_sign + 8) % 12);
    let p9 = &chart.planets[l9.index()];
    if (p9.dignity == "Exalted" || p9.dignity == "Own Sign") && (in_kendra(p9.house) || matches!(p9.house, 5 | 9)) {
        hits.push(YogaHit {
            name: "Lakshmi Yoga",
            category: "Fortune & Grace",
            description: format!("9th lord {l9:?} is {} in auspicious house {}.", p9.dignity, p9.house),
            strength: "Strong",
        });
    }

    if hits.is_empty() {
        hits.push(YogaHit {
            name: "General Chart Balance",
            category: "Overview",
            description: "No extreme named classical yoga triggered under strict rules; evaluate individual house lords and dasha sequence.".into(),
            strength: "Neutral",
        });
    }
    hits
}

pub fn detect_conjunctions(chart: &ChartData) -> Vec<(usize, usize, Vec<Planet>)> {
    let mut by_sign: Vec<Vec<Planet>> = vec![Vec::new(); 12];
    for p in Planet::ALL {
        by_sign[chart.planets[p.index()].sign].push(p);
    }
    let mut out = Vec::new();
    for (sign, list) in by_sign.into_iter().enumerate() {
        if list.len() >= 2 {
            let house = house_from(chart.lagna_sign, sign);
            out.push((house, sign, list));
        }
    }
    out.sort_by_key(|x| x.0);
    out
}
