//! تحويل الحروف العربية لأشكالها المتصلة (isolated/final/initial/medial) + لام-ألف،
//! للخطوط اللي مفيهاش جداول تشكيل عربية. نفس اللي بتعمله باكدج bidi في دارت قبل الرسم.

use crate::arabic_forms_data::{FormRow, LIGATURES, FORMS};

fn row(base: char) -> Option<&'static FormRow> {
    FORMS.iter().find(|r| r.0 == base)
}

/// هل الحرف بيتصل باللي بعده (شماله)؟
fn joins_forward(base: char) -> bool {
    row(base).map(|r| r.3 != '\0').unwrap_or(false)
}

/// هل الحرف بيتصل باللي قبله (يمينه)؟
fn joins_backward(base: char) -> bool {
    row(base).map(|r| r.2 != '\0').unwrap_or(false)
}

pub fn to_forms(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        // لام + ألف = حرف واحد
        if let Some(&next) = chars.get(i + 1) {
            if let Some(lig) = LIGATURES.iter().find(|l| l.0 == ch && l.1 == next) {
                let connects_prev = if i > 0 { joins_forward(chars[i - 1]) } else { false };
                let form = if connects_prev && lig.3 != '\0' { lig.3 } else { lig.2 };
                if form != '\0' {
                    out.push(form);
                    i += 2;
                    continue;
                }
            }
        }
        match row(ch) {
            None => out.push(ch),
            Some(r) => {
                let connects_prev =
                    if i > 0 { joins_forward(chars[i - 1]) && r.2 != '\0' } else { false };
                let connects_next = chars
                    .get(i + 1)
                    .map(|n| joins_backward(*n) && r.3 != '\0')
                    .unwrap_or(false);
                let form = if connects_prev && connects_next {
                    r.4
                } else if connects_prev {
                    r.2
                } else if connects_next {
                    r.3
                } else {
                    r.1
                };
                out.push(if form != '\0' { form } else { ch });
            }
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::to_forms;

    #[test]
    fn lam_alef_ligature() {
        let s = to_forms("لا");
        assert_eq!(s.chars().count(), 1);
    }

    #[test]
    fn word_joins() {
        // "بسم" -> باء ابتدائي، سين وسطي، ميم نهائي
        let s = to_forms("بسم");
        let forms: Vec<char> = s.chars().collect();
        assert_eq!(forms.len(), 3);
        assert_eq!(forms[0], '\u{FE91}'); // باء ابتدائي
        assert_eq!(forms[1], '\u{FEB4}'); // سين وسطي
        assert_eq!(forms[2], '\u{FEE2}'); // ميم نهائي
    }

    #[test]
    fn non_joining_letters_stay_isolated() {
        // "رد" — الراء والدال مش بيتصلوا باللي بعدهم
        let s = to_forms("رد");
        let forms: Vec<char> = s.chars().collect();
        assert_eq!(forms.len(), 2);
    }
}
