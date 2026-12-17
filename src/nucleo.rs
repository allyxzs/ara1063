//! Core of ARA 1063 Urban Mobility Guardian.
//!
//! Each corridor is scored 0-100 from four transparent factors:
//! speed (35%), conflicts (30%), darkness (20%) and pedestrian
//! exposure (15%). Factor scores are also 0-100:
//! - speed:     min(speed_kmh, 80) / 80 * 100
//! - conflicts: min(conflicts_per_day, 20) / 20 * 100
//! - darkness:  100 - lighting_pct
//! - exposure:  min(pedestrians_per_hour, 2000) / 2000 * 100

#[derive(Debug, Clone, PartialEq)]
pub struct Corridor {
    pub name: String,
    pub mode: String,
    pub speed_kmh: f64,
    pub conflicts_per_day: f64,
    pub lighting_pct: f64,
    pub pedestrians_per_hour: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub name: String,
    pub mode: String,
    pub speed_kmh: f64,
    pub conflicts_per_day: f64,
    pub lighting_pct: f64,
    pub pedestrians_per_hour: f64,
    pub speed_score: f64,
    pub conflicts_score: f64,
    pub darkness_score: f64,
    pub exposure_score: f64,
    pub score: f64,
    pub level: &'static str, // low|moderate|high|critical
    pub dominant: &'static str, // speed|conflicts|darkness|exposure
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_score: f64,
    pub critical: usize,
    pub high_or_critical: usize,
    pub worst: String,
    pub ranking: Vec<Assessment>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The four 0-100 factor scores: (speed, conflicts, darkness, exposure).
pub fn factor_scores(c: &Corridor) -> (f64, f64, f64, f64) {
    (
        round2(c.speed_kmh.min(80.0) / 80.0 * 100.0),
        round2(c.conflicts_per_day.min(20.0) / 20.0 * 100.0),
        round2(100.0 - c.lighting_pct),
        round2(c.pedestrians_per_hour.min(2000.0) / 2000.0 * 100.0),
    )
}

pub fn score(c: &Corridor) -> f64 {
    let (s, k, d, e) = factor_scores(c);
    round2(s * 0.35 + k * 0.30 + d * 0.20 + e * 0.15)
}

pub fn level(score: f64) -> &'static str {
    if score >= 75.0 {
        "critical"
    } else if score >= 55.0 {
        "high"
    } else if score >= 35.0 {
        "moderate"
    } else {
        "low"
    }
}

/// Heat band for one 0-100 factor cell in the risk matrix.
pub fn heat(factor: f64) -> &'static str {
    if factor >= 75.0 {
        "red"
    } else if factor >= 50.0 {
        "orange"
    } else if factor >= 30.0 {
        "amber"
    } else {
        "green"
    }
}

/// Dominant factor by weighted contribution to the final score.
pub fn dominant(c: &Corridor) -> &'static str {
    let (s, k, d, e) = factor_scores(c);
    let mut best = ("speed", s * 0.35);
    for cand in [
        ("conflicts", k * 0.30),
        ("darkness", d * 0.20),
        ("exposure", e * 0.15),
    ] {
        if cand.1 > best.1 {
            best = cand;
        }
    }
    best.0
}

pub fn actions_for(dominant: &str) -> Vec<&'static str> {
    match dominant {
        "speed" => vec!["reduce_speed", "signal_timing", "traffic_calming"],
        "conflicts" => vec!["protected_crossing", "signal_timing", "separate_modes"],
        "darkness" => vec!["improve_lighting", "reflective_signage", "night_audit"],
        _ => vec!["protected_crossing", "widen_sidewalk", "pedestrian_refuge"],
    }
}

fn validate(c: &Corridor) -> Result<(), String> {
    if c.name.trim().is_empty() {
        return Err("corridor without name".into());
    }
    if c.mode.trim().is_empty() {
        return Err(format!("corridor without mode: {}", c.name));
    }
    if !(0.0..=120.0).contains(&c.speed_kmh) {
        return Err(format!("speed_kmh out of 0..120 in {}", c.name));
    }
    if !(0.0..=100.0).contains(&c.conflicts_per_day) {
        return Err(format!("conflicts_per_day out of 0..100 in {}", c.name));
    }
    if !(0.0..=100.0).contains(&c.lighting_pct) {
        return Err(format!("lighting_pct out of 0..100 in {}", c.name));
    }
    if !(0.0..=10000.0).contains(&c.pedestrians_per_hour) {
        return Err(format!("pedestrians_per_hour out of 0..10000 in {}", c.name));
    }
    Ok(())
}

pub fn assess(corridors: &[Corridor]) -> Result<Summary, String> {
    if corridors.is_empty() {
        return Err("no corridors".into());
    }
    let mut ranking = Vec::new();
    for c in corridors {
        validate(c)?;
        let (s, k, d, e) = factor_scores(c);
        let sc = score(c);
        let dom = dominant(c);
        ranking.push(Assessment {
            name: c.name.clone(),
            mode: c.mode.clone(),
            speed_kmh: c.speed_kmh,
            conflicts_per_day: c.conflicts_per_day,
            lighting_pct: c.lighting_pct,
            pedestrians_per_hour: c.pedestrians_per_hour,
            speed_score: s,
            conflicts_score: k,
            darkness_score: d,
            exposure_score: e,
            score: sc,
            level: level(sc),
            dominant: dom,
            actions: actions_for(dom),
        });
    }
    ranking.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap()
            .then_with(|| a.name.cmp(&b.name))
    });
    let mean = round2(ranking.iter().map(|a| a.score).sum::<f64>() / ranking.len() as f64);
    Ok(Summary {
        count: ranking.len(),
        mean_score: mean,
        critical: ranking.iter().filter(|a| a.level == "critical").count(),
        high_or_critical: ranking
            .iter()
            .filter(|a| a.level == "critical" || a.level == "high")
            .count(),
        worst: ranking[0].name.clone(),
        ranking,
    })
}

pub fn demo_corridors() -> Vec<Corridor> {
    vec![
        Corridor { name: "North Arterial".into(), mode: "car".into(), speed_kmh: 78.0, conflicts_per_day: 16.0, lighting_pct: 35.0, pedestrians_per_hour: 900.0 },
        Corridor { name: "Central Avenue".into(), mode: "bus".into(), speed_kmh: 62.0, conflicts_per_day: 14.0, lighting_pct: 45.0, pedestrians_per_hour: 1450.0 },
        Corridor { name: "Market Street".into(), mode: "mixed".into(), speed_kmh: 48.0, conflicts_per_day: 18.0, lighting_pct: 60.0, pedestrians_per_hour: 1800.0 },
        Corridor { name: "Riverside Bike Lane".into(), mode: "cycling".into(), speed_kmh: 32.0, conflicts_per_day: 9.0, lighting_pct: 25.0, pedestrians_per_hour: 650.0 },
        Corridor { name: "Hospital Crossing".into(), mode: "pedestrian".into(), speed_kmh: 38.0, conflicts_per_day: 11.0, lighting_pct: 80.0, pedestrians_per_hour: 1200.0 },
        Corridor { name: "Quiet School Zone".into(), mode: "pedestrian".into(), speed_kmh: 24.0, conflicts_per_day: 3.0, lighting_pct: 92.0, pedestrians_per_hour: 500.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let acts: Vec<String> = a.actions.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"name\":\"{}\",\"mode\":\"{}\",\"speed_kmh\":{},\"conflicts_per_day\":{},\"lighting_pct\":{},\"pedestrians_per_hour\":{},\"speed_score\":{},\"conflicts_score\":{},\"darkness_score\":{},\"exposure_score\":{},\"score\":{},\"level\":\"{}\",\"dominant\":\"{}\",\"actions\":[{}]}}",
                crate::json::escape(&a.name),
                crate::json::escape(&a.mode),
                a.speed_kmh, a.conflicts_per_day, a.lighting_pct, a.pedestrians_per_hour,
                a.speed_score, a.conflicts_score, a.darkness_score, a.exposure_score,
                a.score, a.level, a.dominant, acts.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1063\",\"date\":\"2026-12-17\",\"count\":{},\"mean_score\":{},\"critical\":{},\"high_or_critical\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_score, s.critical, s.high_or_critical,
        crate::json::escape(&s.worst), items.join(",")
    )
}
