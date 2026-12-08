//! أصول الطباعة مضمّنة وقت البناء: نفس خطوط ولوجوهات تطبيق أندرويد.
//! الطريق ده بيخلّي الملف التنفيذي مستقل (مفيش ملفات جنبه وقت التشغيل).

use donor_pdf::layout::Logos;
use donor_pdf::FontBytes;

const SEGOE_BOLD: &[u8] = include_bytes!("../../../assets/fonts/SegoeUI-Bold.ttf");
const TAJAWAL_BOLD: &[u8] = include_bytes!("../../../assets/fonts/Tajawal-Bold.ttf");
const ALEXANDRIA: &[u8] = include_bytes!("../../../assets/fonts/Alexandria-Regular.ttf");
const CAIRO_BLACK: &[u8] = include_bytes!("../../../assets/fonts/Cairo-Black.ttf");
const NOTO_KUFI: &[u8] = include_bytes!("../../../assets/fonts/NotoKufiArabic-Regular.ttf");
const CHANGA: &[u8] = include_bytes!("../../../assets/fonts/Changa-Regular.ttf");
const NOTO_EMOJI: &[u8] = include_bytes!("../../../assets/fonts/NotoEmoji-Regular.ttf");
const LOGO_DEFAULT: &[u8] = include_bytes!("../../../assets/images/logo_default.jpg");
const LOGO_NOOR: &[u8] = include_bytes!("../../../assets/images/logo_noor.jpg");

pub fn fonts() -> FontBytes {
    FontBytes {
        ui: SEGOE_BOLD.to_vec(),
        org: TAJAWAL_BOLD.to_vec(),
        coop: ALEXANDRIA.to_vec(),
        title: CAIRO_BLACK.to_vec(),
        name: NOTO_KUFI.to_vec(),
        notes: CHANGA.to_vec(),
        emoji: Some(NOTO_EMOJI.to_vec()),
    }
}

pub fn logos() -> Logos {
    Logos {
        default_logo: Some(LOGO_DEFAULT.to_vec()),
        noor_logo: Some(LOGO_NOOR.to_vec()),
    }
}
