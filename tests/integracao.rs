use ara1563::grafico::chart_svg;
use ara1563::json::parse_input;
use ara1563::nucleo::{assess, band, demo_input, parse_date, readiness, summary_json};
use ara1563::web::PAGE;

#[test]
fn demo_notebook() {
    let s = assess(&demo_input()).unwrap();
    assert_eq!(s.kpis[0].value, "4");
    assert_eq!(s.kpis[1].value, "2");
    assert_eq!(s.kpis[3].value, "3");
    assert!(s.actions.contains(&"renew_soon".to_string()));
    assert!(s.actions.contains(&"attorney_review".to_string()));
}

#[test]
fn readiness_and_bands() {
    let inp = demo_input();
    assert_eq!(readiness(&inp.marks[0]), 100);
    assert_eq!(readiness(&inp.marks[1]), 40);
    assert_eq!(readiness(&inp.marks[3]), 0);
    assert_eq!(band(100, &inp.marks[0]), "ready");
    assert_eq!(band(0, &inp.marks[3]), "blocked");
}

#[test]
fn dates() {
    let a = parse_date("2026-12-18").unwrap();
    let b = parse_date("2027-03-15").unwrap();
    assert_eq!(b - a, 87);
    assert!(parse_date("18/12/2026").is_none());
}

#[test]
fn errors() {
    let mut inp = demo_input();
    inp.marks.clear();
    assert!(assess(&inp).is_err());
    let mut inp2 = demo_input();
    inp2.marks[0].status = "whatever".into();
    assert!(assess(&inp2).is_err());
    assert!(parse_input("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/marcas.json").unwrap();
    let inp = parse_input(&raw).unwrap();
    assert_eq!(inp.marks.len(), 4);
    let s = assess(&inp).unwrap();
    assert!(summary_json(&s).contains("\"kpis\""));
    assert!(summary_json(&s).contains("NOVA LUME"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("VELA NORTE"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "\"en\":",
        "\"pt\":",
        "\"es\":",
        "localStorage",
        "ara1563-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in [
        "title",
        "subtitle",
        "indicators",
        "next_steps",
        "run",
        "limits",
        "hero",
    ] {
        let n = PAGE.matches(&format!("\"{key}\":")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "127.0.0.1:15630",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
