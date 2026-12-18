use ara1927::grafico::grafico_svg;
use ara1927::json;
use ara1927::nucleo::{build, demo_result, find, PANTRY};
use ara1927::web::PAGE;

#[test]
fn pantry_catalog_is_complete() {
    assert_eq!(PANTRY.len(), 12);
    assert!(find("Orange Juice").is_some());
    assert!(find("vodka").is_none(), "alcohol-free pantry only");
}

#[test]
fn demo_blend_is_balanced() {
    let d = demo_result();
    assert_eq!(d.get("verdict").and_then(|v| v.as_str()), Some("balanced"));
    assert_eq!(d.get("volumeMl").and_then(|v| v.as_num()), Some(335.0));
    let items = d.get("items").and_then(|v| v.as_arr()).unwrap();
    assert_eq!(items.len(), 5);
    let sugar = d.get("sugarG").and_then(|v| v.as_num()).unwrap();
    assert!(sugar > 25.0 && sugar < 40.0, "sugar {}", sugar);
}

#[test]
fn syrup_heavy_blend_tips_sweet() {
    let input = json::parse(r#"{"parts":[{"name":"grenadine","ml":80},{"name":"apple juice","ml":100}]}"#).unwrap();
    let d = build(&input).unwrap();
    assert_eq!(d.get("verdict").and_then(|v| v.as_str()), Some("sweet"));
}

#[test]
fn citrus_only_blend_tips_tart() {
    let input = json::parse(r#"{"parts":[{"name":"lime juice","ml":60},{"name":"sparkling water","ml":120}]}"#).unwrap();
    let d = build(&input).unwrap();
    assert_eq!(d.get("verdict").and_then(|v| v.as_str()), Some("tart"));
}

#[test]
fn unknown_ingredient_and_empty_parts_are_rejected() {
    let bad = json::parse(r#"{"parts":[{"name":"vodka","ml":50}]}"#).unwrap();
    assert!(build(&bad).is_err());
    let empty = json::parse(r#"{"parts":[]}"#).unwrap();
    assert!(build(&empty).is_err());
}

#[test]
fn grafico_is_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Fizz share"));
}

#[test]
fn page_is_trilingual_with_saved_preference() {
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "ara1927-lang"] {
        assert!(PAGE.contains(frag), "missing {}", frag);
    }
    let seg = PAGE.split("const I18N=").nth(1).unwrap().split(";\nlet lang").next().unwrap();
    let dicts = json::parse(seg).unwrap();
    let keys = |lang: &str| match dicts.get(lang) {
        Some(json::Value::Obj(pairs)) => {
            let mut ks: Vec<String> = pairs.iter().map(|(k, _)| k.clone()).collect();
            ks.sort();
            ks
        }
        _ => panic!("missing dict {}", lang),
    };
    assert!(keys("en").len() >= 15);
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
}

#[test]
fn readmes_exist_and_cross_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
