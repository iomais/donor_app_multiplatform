//! جداول أشكال الحروف العربية (Presentation Forms-B).
//! مولّدة من بيانات يونيكود: أساس -> (منفصل، نهائي، ابتدائي، وسطي)، و0 يعني مش موجود.
//! بنستخدمها للخطوط اللي مفيهاش جداول GSUB عربية (زي SegoeUI-Bold).

pub type FormRow = (char, char, char, char, char);

pub const FORMS: &[FormRow] = &[
    (char::from_u32(0x0621).unwrap(), char::from_u32(0xFE80).unwrap(), 0 as char, 0 as char, 0 as char),
    (char::from_u32(0x0622).unwrap(), char::from_u32(0xFE81).unwrap(), char::from_u32(0xFE82).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0623).unwrap(), char::from_u32(0xFE83).unwrap(), char::from_u32(0xFE84).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0624).unwrap(), char::from_u32(0xFE85).unwrap(), char::from_u32(0xFE86).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0625).unwrap(), char::from_u32(0xFE87).unwrap(), char::from_u32(0xFE88).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0626).unwrap(), char::from_u32(0xFE89).unwrap(), char::from_u32(0xFE8A).unwrap(), char::from_u32(0xFE8B).unwrap(), char::from_u32(0xFE8C).unwrap()),
    (char::from_u32(0x0627).unwrap(), char::from_u32(0xFE8D).unwrap(), char::from_u32(0xFE8E).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0628).unwrap(), char::from_u32(0xFE8F).unwrap(), char::from_u32(0xFE90).unwrap(), char::from_u32(0xFE91).unwrap(), char::from_u32(0xFE92).unwrap()),
    (char::from_u32(0x0629).unwrap(), char::from_u32(0xFE93).unwrap(), char::from_u32(0xFE94).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x062A).unwrap(), char::from_u32(0xFE95).unwrap(), char::from_u32(0xFE96).unwrap(), char::from_u32(0xFE97).unwrap(), char::from_u32(0xFE98).unwrap()),
    (char::from_u32(0x062B).unwrap(), char::from_u32(0xFE99).unwrap(), char::from_u32(0xFE9A).unwrap(), char::from_u32(0xFE9B).unwrap(), char::from_u32(0xFE9C).unwrap()),
    (char::from_u32(0x062C).unwrap(), char::from_u32(0xFE9D).unwrap(), char::from_u32(0xFE9E).unwrap(), char::from_u32(0xFE9F).unwrap(), char::from_u32(0xFEA0).unwrap()),
    (char::from_u32(0x062D).unwrap(), char::from_u32(0xFEA1).unwrap(), char::from_u32(0xFEA2).unwrap(), char::from_u32(0xFEA3).unwrap(), char::from_u32(0xFEA4).unwrap()),
    (char::from_u32(0x062E).unwrap(), char::from_u32(0xFEA5).unwrap(), char::from_u32(0xFEA6).unwrap(), char::from_u32(0xFEA7).unwrap(), char::from_u32(0xFEA8).unwrap()),
    (char::from_u32(0x062F).unwrap(), char::from_u32(0xFEA9).unwrap(), char::from_u32(0xFEAA).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0630).unwrap(), char::from_u32(0xFEAB).unwrap(), char::from_u32(0xFEAC).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0631).unwrap(), char::from_u32(0xFEAD).unwrap(), char::from_u32(0xFEAE).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0632).unwrap(), char::from_u32(0xFEAF).unwrap(), char::from_u32(0xFEB0).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0633).unwrap(), char::from_u32(0xFEB1).unwrap(), char::from_u32(0xFEB2).unwrap(), char::from_u32(0xFEB3).unwrap(), char::from_u32(0xFEB4).unwrap()),
    (char::from_u32(0x0634).unwrap(), char::from_u32(0xFEB5).unwrap(), char::from_u32(0xFEB6).unwrap(), char::from_u32(0xFEB7).unwrap(), char::from_u32(0xFEB8).unwrap()),
    (char::from_u32(0x0635).unwrap(), char::from_u32(0xFEB9).unwrap(), char::from_u32(0xFEBA).unwrap(), char::from_u32(0xFEBB).unwrap(), char::from_u32(0xFEBC).unwrap()),
    (char::from_u32(0x0636).unwrap(), char::from_u32(0xFEBD).unwrap(), char::from_u32(0xFEBE).unwrap(), char::from_u32(0xFEBF).unwrap(), char::from_u32(0xFEC0).unwrap()),
    (char::from_u32(0x0637).unwrap(), char::from_u32(0xFEC1).unwrap(), char::from_u32(0xFEC2).unwrap(), char::from_u32(0xFEC3).unwrap(), char::from_u32(0xFEC4).unwrap()),
    (char::from_u32(0x0638).unwrap(), char::from_u32(0xFEC5).unwrap(), char::from_u32(0xFEC6).unwrap(), char::from_u32(0xFEC7).unwrap(), char::from_u32(0xFEC8).unwrap()),
    (char::from_u32(0x0639).unwrap(), char::from_u32(0xFEC9).unwrap(), char::from_u32(0xFECA).unwrap(), char::from_u32(0xFECB).unwrap(), char::from_u32(0xFECC).unwrap()),
    (char::from_u32(0x063A).unwrap(), char::from_u32(0xFECD).unwrap(), char::from_u32(0xFECE).unwrap(), char::from_u32(0xFECF).unwrap(), char::from_u32(0xFED0).unwrap()),
    (char::from_u32(0x0641).unwrap(), char::from_u32(0xFED1).unwrap(), char::from_u32(0xFED2).unwrap(), char::from_u32(0xFED3).unwrap(), char::from_u32(0xFED4).unwrap()),
    (char::from_u32(0x0642).unwrap(), char::from_u32(0xFED5).unwrap(), char::from_u32(0xFED6).unwrap(), char::from_u32(0xFED7).unwrap(), char::from_u32(0xFED8).unwrap()),
    (char::from_u32(0x0643).unwrap(), char::from_u32(0xFED9).unwrap(), char::from_u32(0xFEDA).unwrap(), char::from_u32(0xFEDB).unwrap(), char::from_u32(0xFEDC).unwrap()),
    (char::from_u32(0x0644).unwrap(), char::from_u32(0xFEDD).unwrap(), char::from_u32(0xFEDE).unwrap(), char::from_u32(0xFEDF).unwrap(), char::from_u32(0xFEE0).unwrap()),
    (char::from_u32(0x0645).unwrap(), char::from_u32(0xFEE1).unwrap(), char::from_u32(0xFEE2).unwrap(), char::from_u32(0xFEE3).unwrap(), char::from_u32(0xFEE4).unwrap()),
    (char::from_u32(0x0646).unwrap(), char::from_u32(0xFEE5).unwrap(), char::from_u32(0xFEE6).unwrap(), char::from_u32(0xFEE7).unwrap(), char::from_u32(0xFEE8).unwrap()),
    (char::from_u32(0x0647).unwrap(), char::from_u32(0xFEE9).unwrap(), char::from_u32(0xFEEA).unwrap(), char::from_u32(0xFEEB).unwrap(), char::from_u32(0xFEEC).unwrap()),
    (char::from_u32(0x0648).unwrap(), char::from_u32(0xFEED).unwrap(), char::from_u32(0xFEEE).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x0649).unwrap(), char::from_u32(0xFEEF).unwrap(), char::from_u32(0xFEF0).unwrap(), 0 as char, 0 as char),
    (char::from_u32(0x064A).unwrap(), char::from_u32(0xFEF1).unwrap(), char::from_u32(0xFEF2).unwrap(), char::from_u32(0xFEF3).unwrap(), char::from_u32(0xFEF4).unwrap()),
];

pub type LigRow = (char, char, char, char);

pub const LIGATURES: &[LigRow] = &[
    (char::from_u32(0x0644).unwrap(), char::from_u32(0x0622).unwrap(), char::from_u32(0xFEF5).unwrap(), char::from_u32(0xFEF6).unwrap()),
    (char::from_u32(0x0644).unwrap(), char::from_u32(0x0623).unwrap(), char::from_u32(0xFEF7).unwrap(), char::from_u32(0xFEF8).unwrap()),
    (char::from_u32(0x0644).unwrap(), char::from_u32(0x0625).unwrap(), char::from_u32(0xFEF9).unwrap(), char::from_u32(0xFEFA).unwrap()),
    (char::from_u32(0x0644).unwrap(), char::from_u32(0x0627).unwrap(), char::from_u32(0xFEFB).unwrap(), char::from_u32(0xFEFC).unwrap()),
];
