use ara1063::grafico::chart_svg;
use ara1063::json::parse_corridors;
use ara1063::nucleo::{
    actions_for, assess, demo_corridors, dominant, factor_scores, heat, level, score,
    summary_json, Corridor,
};
use ara1063::web::PAGE;

fn corridor(name: &str, speed: f64, conflicts: f64, lighting: f64, ped: f64) -> Corridor {
    Corridor {
        name: name.into(),
        mode: "mixed".into(),
        speed_kmh: speed,
        conflicts_per_day: conflicts,
        lighting_pct: lighting,
        pedestrians_per_hour: ped,
    }
}

#[test]
fn demo_ranking() {
    let s = assess(&demo_corridors()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.worst, "North Arterial");
    assert_eq!(s.ranking[0].score, 77.88);
    assert_eq!(s.ranking[0].level, "critical");
    assert_eq!(s.mean_score, 55.21);
    assert_eq!(s.critical, 1);
    assert_eq!(s.high_or_critical, 3);
    assert!(s.ranking.windows(2).all(|w| w[0].score >= w[1].score));
    assert_eq!(s.ranking[5].level, "low");
}

#[test]
fn factor_scores_and_weighted_score() {
    // speed 80 -> 100, conflicts 20 -> 100, lighting 0 -> darkness 100,
    // pedestrians 2000 -> 100: a maximally risky corridor scores 100.
    let worst = corridor("x", 80.0, 20.0, 0.0, 2000.0);
    assert_eq!(factor_scores(&worst), (100.0, 100.0, 100.0, 100.0));
    assert_eq!(score(&worst), 100.0);
    // Caps: beyond the reference values the factors saturate at 100.
    let over = corridor("y", 120.0, 40.0, 0.0, 5000.0);
    assert_eq!(score(&over), 100.0);
    // Calm, well lit, empty: only darkness-free speed contributes.
    let calm = corridor("z", 40.0, 0.0, 100.0, 0.0);
    assert_eq!(factor_scores(&calm), (50.0, 0.0, 0.0, 0.0));
    assert_eq!(score(&calm), 17.5); // 50 * 0.35
}

#[test]
fn levels_and_heat() {
    assert_eq!(level(75.0), "critical");
    assert_eq!(level(74.99), "high");
    assert_eq!(level(55.0), "high");
    assert_eq!(level(35.0), "moderate");
    assert_eq!(level(34.99), "low");
    assert_eq!(heat(80.0), "red");
    assert_eq!(heat(60.0), "orange");
    assert_eq!(heat(40.0), "amber");
    assert_eq!(heat(10.0), "green");
}

#[test]
fn dominant_factor_drives_actions() {
    let fast = corridor("fast", 78.0, 1.0, 95.0, 50.0);
    assert_eq!(dominant(&fast), "speed");
    assert!(actions_for("speed").contains(&"reduce_speed"));

    let clash = corridor("clash", 20.0, 19.0, 90.0, 100.0);
    assert_eq!(dominant(&clash), "conflicts");
    assert!(actions_for("conflicts").contains(&"protected_crossing"));
    assert!(actions_for("conflicts").contains(&"signal_timing"));

    let dark = corridor("dark", 15.0, 1.0, 5.0, 80.0);
    assert_eq!(dominant(&dark), "darkness");
    assert!(actions_for("darkness").contains(&"improve_lighting"));

    let crowded = corridor("crowded", 10.0, 0.0, 100.0, 2000.0);
    assert_eq!(dominant(&crowded), "exposure");
    assert!(actions_for("exposure").contains(&"pedestrian_refuge"));
}

#[test]
fn errors() {
    assert!(assess(&[]).is_err());
    assert!(assess(&[corridor("x", 121.0, 0.0, 50.0, 0.0)]).is_err());
    assert!(assess(&[corridor("x", 30.0, -1.0, 50.0, 0.0)]).is_err());
    assert!(assess(&[corridor("x", 30.0, 0.0, 101.0, 0.0)]).is_err());
    assert!(assess(&[corridor("x", 30.0, 0.0, 50.0, 10001.0)]).is_err());
    assert!(assess(&[corridor("", 30.0, 0.0, 50.0, 0.0)]).is_err());
    let mut no_mode = corridor("x", 30.0, 0.0, 50.0, 0.0);
    no_mode.mode = String::new();
    assert!(assess(&[no_mode]).is_err());
    assert!(parse_corridors("{}").is_err());
    assert!(parse_corridors("{\"corridors\":[{\"name\":\"x\"}]}").is_err());
}

#[test]
fn parse_example_bare_array_and_json() {
    let raw = std::fs::read_to_string("exemplo/corredores.json").unwrap();
    let corridors = parse_corridors(&raw).unwrap();
    assert_eq!(corridors.len(), 6);
    assert_eq!(corridors[0].mode, "car");
    let s = assess(&corridors).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"worst\":\"North Arterial\""));
    assert!(json.contains("\"mean_score\":55.21"));
    assert!(json.contains("\"critical\":1"));
    assert!(json.contains("\"reduce_speed\""));

    let bare = r#"[{"name":"Solo","mode":"bus","speed_kmh":50,"conflicts_per_day":5,"lighting_pct":70,"pedestrians_per_hour":300}]"#;
    let one = parse_corridors(bare).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].name, "Solo");
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_corridors()), chart_svg(&demo_corridors()));
    assert!(chart_svg(&demo_corridors()).contains("North Arterial"));
    assert!(chart_svg(&demo_corridors()).contains("#ff6b6b"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1063-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "#ff6b6b",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every dictionary key must exist exactly once per language (en/pt/es).
    for key in [
        "title", "subtitle", "matrix", "plan", "ranking", "try", "tryhint", "analyze",
        "limits", "corridor", "mode", "speed", "conflicts", "darkness", "exposure",
        "lighting", "pedestrians", "score", "mean", "criticalcount", "worst", "low",
        "moderate", "high", "critical", "car", "bus", "mixed", "cycling", "pedestrian",
        "reduce_speed", "signal_timing", "traffic_calming", "protected_crossing",
        "separate_modes", "improve_lighting", "reflective_signage", "night_audit",
        "widen_sidewalk", "pedestrian_refuge", "ok", "err",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} should appear in en, pt and es");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "assets/logo.svg",
            "assets/print.png",
            "assets/grafico.svg",
            "127.0.0.1:10630",
            "North Arterial",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
