use crate::astro::{calculate_chart, ChartData, Planet};
use crate::config::BirthProfile;

#[derive(Debug, Clone)]
pub struct TransitRow {
    pub planet: Planet,
    pub transit_sign: usize,
    pub deg_in_sign: f64,
    pub house_from_lagna: usize,
    pub house_from_moon: usize,
    pub retrograde: bool,
    pub effect: &'static str,
}

fn gochara_effect(p: Planet, house_from_moon: usize) -> &'static str {
    let fav = match p {
        Planet::Sun => &[3, 6, 10, 11][..],
        Planet::Moon => &[1, 3, 6, 7, 10, 11][..],
        Planet::Mars => &[3, 6, 11][..],
        Planet::Mercury => &[2, 4, 6, 8, 10, 11][..],
        Planet::Jupiter => &[2, 5, 7, 9, 11][..],
        Planet::Venus => &[1, 2, 3, 4, 5, 8, 9, 11, 12][..],
        Planet::Saturn => &[3, 6, 11][..],
        Planet::Rahu | Planet::Ketu => &[3, 6, 11][..],
    };
    if fav.contains(&house_from_moon) {
        "Favorable"
    } else if matches!(house_from_moon, 8 | 12) {
        "Challenging"
    } else {
        "Neutral"
    }
}

pub fn compute_transits(natal: &ChartData, year: i32, month: u32, day: u32, hour: u32, minute: u32) -> (ChartData, Vec<TransitRow>) {
    let mut tp: BirthProfile = natal.profile.clone();
    tp.name = "Transit".into();
    tp.year = year;
    tp.month = month;
    tp.day = day;
    tp.hour = hour;
    tp.minute = minute;
    tp.second = 0;

    let tchart = calculate_chart(&tp, natal.ayanamsha_mode, natal.true_node, natal.house_system);
    let moon_sign = natal.planets[Planet::Moon.index()].sign;
    let rows = Planet::ALL
        .iter()
        .map(|&p| {
            let tp_pos = &tchart.planets[p.index()];
            let h_lagna = ((tp_pos.sign + 12 - natal.lagna_sign) % 12) + 1;
            let h_moon = ((tp_pos.sign + 12 - moon_sign) % 12) + 1;
            TransitRow {
                planet: p,
                transit_sign: tp_pos.sign,
                deg_in_sign: tp_pos.deg_in_sign,
                house_from_lagna: h_lagna,
                house_from_moon: h_moon,
                retrograde: tp_pos.retrograde,
                effect: gochara_effect(p, h_moon),
            }
        })
        .collect();
    (tchart, rows)
}
