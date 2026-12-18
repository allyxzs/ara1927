//! ARA 1927 core: pantry catalog and blend scoring. Pure functions.
use crate::json::{n, obj, s, Value};

pub struct Ingredient {
    pub name: &'static str,
    pub kind: &'static str,
    pub sugar: f64, // g per 100 ml
    pub acid: f64,  // 0-10
    pub aroma: f64, // 0-10
    pub kcal: f64,  // per 100 ml
}

pub const PANTRY: &[Ingredient] = &[
    Ingredient { name: "orange juice", kind: "juice", sugar: 10.0, acid: 5.0, aroma: 7.0, kcal: 45.0 },
    Ingredient { name: "pineapple juice", kind: "juice", sugar: 13.0, acid: 6.0, aroma: 8.0, kcal: 53.0 },
    Ingredient { name: "lime juice", kind: "citrus", sugar: 2.0, acid: 10.0, aroma: 8.0, kcal: 25.0 },
    Ingredient { name: "lemon juice", kind: "citrus", sugar: 2.5, acid: 10.0, aroma: 7.0, kcal: 29.0 },
    Ingredient { name: "apple juice", kind: "juice", sugar: 11.0, acid: 3.0, aroma: 5.0, kcal: 46.0 },
    Ingredient { name: "grape juice", kind: "juice", sugar: 15.0, acid: 4.0, aroma: 6.0, kcal: 60.0 },
    Ingredient { name: "watermelon juice", kind: "juice", sugar: 6.0, acid: 2.0, aroma: 6.0, kcal: 30.0 },
    Ingredient { name: "coconut water", kind: "base", sugar: 4.0, acid: 1.0, aroma: 4.0, kcal: 19.0 },
    Ingredient { name: "mint syrup", kind: "syrup", sugar: 55.0, acid: 0.0, aroma: 9.0, kcal: 220.0 },
    Ingredient { name: "grenadine", kind: "syrup", sugar: 60.0, acid: 1.0, aroma: 5.0, kcal: 240.0 },
    Ingredient { name: "ginger ale", kind: "fizz", sugar: 9.0, acid: 3.0, aroma: 7.0, kcal: 36.0 },
    Ingredient { name: "sparkling water", kind: "fizz", sugar: 0.0, acid: 2.0, aroma: 0.0, kcal: 0.0 },
];

pub fn find(name: &str) -> Option<&'static Ingredient> {
    let key = name.trim().to_lowercase();
    PANTRY.iter().find(|i| i.name == key)
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn build(input: &Value) -> Result<Value, String> {
    let parts = input.get("parts").and_then(|v| v.as_arr())
        .ok_or("parts must be a non-empty array")?;
    if parts.is_empty() {
        return Err("parts must be a non-empty array".to_string());
    }
    let sparkling = input.get("sparkling").map(|v| v.as_bool()).unwrap_or(false);
    let mut volume = 0.0;
    let mut sugar_g = 0.0;
    let mut kcal = 0.0;
    let mut acid_w = 0.0;
    let mut aroma_w = 0.0;
    let mut fizz_ml = 0.0;
    let mut rows: Vec<(&Ingredient, f64)> = Vec::new();
    for part in parts {
        let name = part.get("name").and_then(|v| v.as_str()).ok_or("each part needs a name")?;
        let ml = part.get("ml").and_then(|v| v.as_num()).ok_or("each part needs ml")?;
        if ml <= 0.0 {
            return Err("each part needs ml > 0".to_string());
        }
        let ing = find(name).ok_or_else(|| format!("unknown ingredient: {} (see pantry catalog)", name))?;
        volume += ml;
        sugar_g += ml * ing.sugar / 100.0;
        kcal += ml * ing.kcal / 100.0;
        acid_w += ml * ing.acid;
        aroma_w += ml * ing.aroma;
        if ing.kind == "fizz" {
            fizz_ml += ml;
        }
        rows.push((ing, ml));
    }
    let sugar_per_100 = sugar_g / volume * 100.0;
    let acid_idx = acid_w / volume;
    let aroma_idx = aroma_w / volume;
    let fizz_share = if sparkling { (fizz_ml / volume).max(0.25) } else { fizz_ml / volume };
    // Sweet-acid balance: sugar g/100ml vs acid index, sweet spot near 1.6.
    let ratio = if acid_idx > 0.1 { sugar_per_100 / acid_idx } else { 9.9 };
    let balance_score = if (1.1..=2.2).contains(&ratio) {
        100.0
    } else if ratio < 1.1 {
        (100.0 - (1.1 - ratio) * 70.0).max(0.0)
    } else {
        (100.0 - (ratio - 2.2) * 28.0).max(0.0)
    };
    let fizz_score = (fizz_share * 220.0).min(100.0);
    let aroma_score = (aroma_idx * 14.0).min(100.0);
    let score = (0.6 * balance_score + 0.2 * fizz_score + 0.2 * aroma_score).round();
    let (verdict, tip) = if ratio > 2.2 {
        ("sweet", "add 15-20 ml lime/lemon juice or top with sparkling water")
    } else if ratio < 1.1 {
        ("tart", "add 10 ml syrup or swap in a sweeter juice")
    } else if fizz_share < 0.15 && aroma_idx < 5.0 {
        ("flat", "top with sparkling water or add a mint/basil syrup")
    } else {
        ("balanced", "serve over plenty of ice with a citrus wheel")
    };
    let items: Vec<Value> = rows.iter().map(|(ing, ml)| {
        obj(vec![
            ("label", s(ing.name)),
            ("value", s(&format!("{} ml", ml.round() as i64))),
            ("sub", s(&format!("{} · sugar {} g/100ml · acid {} · aroma {}", ing.kind, ing.sugar, ing.acid, ing.aroma))),
            ("level", n((ml / volume * 100.0).round())),
        ])
    }).collect();
    Ok(obj(vec![
        ("verdict", s(verdict)),
        ("tip", s(tip)),
        ("score", n(score)),
        ("volumeMl", n(round1(volume))),
        ("sugarG", n(round1(sugar_g))),
        ("sugarPer100ml", n(round1(sugar_per_100))),
        ("acidIndex", n(round1(acid_idx))),
        ("aromaIndex", n(round1(aroma_idx))),
        ("kcal", n(kcal.round())),
        ("fizzShare", n(round1(fizz_share * 100.0))),
        ("kpis", Value::Arr(vec![
            s(&format!("{} / 100", score as i64)),
            s(&format!("{} g", round1(sugar_g))),
            s(&format!("{} ml", volume.round() as i64)),
        ])),
        ("items", Value::Arr(items)),
    ]))
}

pub fn demo_input() -> Value {
    crate::json::parse(
        r#"{"sparkling":true,"parts":[
            {"name":"orange juice","ml":120},{"name":"pineapple juice","ml":80},
            {"name":"lime juice","ml":20},{"name":"mint syrup","ml":15},
            {"name":"sparkling water","ml":100}]}"#,
    ).expect("demo json")
}

pub fn demo_result() -> Value {
    build(&demo_input()).expect("demo blend")
}
