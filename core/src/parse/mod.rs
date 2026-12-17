//! محلّل رسائل واتس اب: نقل حرفي لمنطق البرنامج الأصلي (بايثون).
//! الثوابت في regexes.rs مولّدة آليًا من البرنامج الأصلي، والباقي منقول يدويًا.

pub mod regexes;
pub mod all;
pub mod block;
pub mod ctx;
pub mod donor;
pub mod donor_extra;
pub mod donor_parser;
pub mod donor_lines;
pub mod duo;
pub mod intent;
pub mod intent_extra;
pub mod late;
pub mod message;
pub mod notes;
pub mod post_lines;
pub mod record;
pub mod record_parse;
pub mod settings;
pub mod sok;
pub mod slaughter;
pub mod start;
pub mod text;
