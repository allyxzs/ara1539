use ara1539::core::{analyze, parse_input};
use ara1539::grafico::chart_svg;
use ara1539::web::PAGE;
use ara1539::{demo_summary, DEMO_JSON};

#[test]
fn demo_totals() {
    let s = demo_summary();
    assert_eq!(s.headline, "32d");
    assert_eq!(s.status, "watch");
}
#[test]
fn return_dates_and_long_leave() {
    let s = demo_summary();
    assert!(s.rows.iter().any(|r| r.detail.contains("back 2026-10-05")));
    assert!(s.metrics.iter().any(|m| m.label == "Leaves over 15 days" && m.value == "1"));
    assert!(s.metrics.iter().any(|m| m.label == "Current return date" && m.value == "2026-12-19"));
}
#[test]
fn overlap_detected() {
    let raw = DEMO_JSON.replace("2026-10-06", "2026-09-20");
    let s = analyze(&parse_input(&raw).unwrap()).unwrap();
    assert_eq!(s.status, "critical");
    assert!(s.actions.iter().any(|x| x == "avoid_overlap"));
}
#[test]
fn notice_deadline_in_rows() {
    let s = demo_summary();
    assert!(s.rows.iter().any(|r| r.detail.contains("notify by 2026-12-19")));
}
#[test]
fn invalid_rejected() {
    assert!(parse_input("{}").is_err());
    assert!(analyze(&parse_input(&DEMO_JSON.replace("\"days\": 5", "\"days\": 0")).unwrap()).is_err());
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_summary()), chart_svg(&demo_summary()));
}
#[test]
fn trilingual_page_and_readmes() {
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1539-lang"] {
        assert!(PAGE.contains(want), "page missing {}", want);
    }
    let keys = |seg: &str| -> std::collections::HashSet<String> {
        seg.match_indices("\":").filter_map(|(i, _)| {
            let start = seg[..i].rfind('"')? + 1;
            let k = &seg[start..i];
            if k.chars().all(|c| c.is_ascii_lowercase() || c == '_') && !k.is_empty() {
                Some(k.to_string())
            } else { None }
        }).collect()
    };
    let (before, after) = PAGE.split_once("\"pt\": {").unwrap();
    let (pt, es) = after.split_once("\"es\": {").unwrap();
    for k in keys(before) {
        if ["en", "pt", "es"].contains(&k.as_str()) { continue; }
        assert!(keys(pt).contains(&k), "pt missing {}", k);
        assert!(keys(es).contains(&k), "es missing {}", k);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", f, link);
        }
    }
}
