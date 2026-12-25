//! صفوف الرفع للموقع = صفوف تبويب «إضافة» بالحرف: المرافق على نفس السطر
//! بيدخل جوّه الاسم، واللي في صف لوحده بيبقى صف متبرع مستقل.

use serde_json::json;

fn names(rec: &serde_json::Value) -> Vec<String> {
    donor_core::card::site_rows(rec)
        .iter()
        .map(|r| r["name"].as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn companion_inline_joins_the_name() {
    let rec = json!({
        "donors": [
            {"name": "إبراهيم شعبان جلال", "companion": "وزوجته", "companion_inline": true},
            {"name": "مروة السيد طه"}
        ]
    });
    assert_eq!(
        names(&rec),
        vec!["إبراهيم شعبان جلال وزوجته", "مروة السيد طه"]
    );
}

#[test]
fn companion_with_own_row_becomes_a_donor_row() {
    let rec = json!({
        "donors": [
            {"name": "إبراهيم شعبان جلال", "companion": "وزوجته", "companion_inline": true},
            {"name": "مروة السيد طه", "companion": "وبيتهما واولادهم", "companion_inline": false}
        ]
    });
    assert_eq!(
        names(&rec),
        vec![
            "إبراهيم شعبان جلال وزوجته",
            "مروة السيد طه",
            "وبيتهما واولادهم"
        ]
    );
}

#[test]
fn no_companion_field_in_payload() {
    let rec = json!({
        "donors": [
            {"name": "أحمد محمد", "profession": "الحاج", "gender": "ذكر", "sook": "2",
             "companion": "وزوجته", "companion_inline": false}
        ]
    });
    let rows = donor_core::card::site_rows(&rec);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], "أحمد محمد");
    assert_eq!(rows[0]["title2"], "الحاج");
    assert_eq!(rows[0]["sook"], "2");
    assert_eq!(rows[1]["name"], "وزوجته");
    assert!(rows.iter().all(|r| r.get("companion").is_none()));
}
