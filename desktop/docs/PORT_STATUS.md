# حالة نقل محلّل الواتس اب إلى Rust

المرجع: `donor_original.py` (12,941 سطرًا). القاعدة: نفس المدخل يعطي نفس المخرج،
والدليل اختبارات المقارنة في `core/tests/` مع ملفات `core/tests/fixtures/`.

## خلص واتأكد منه

| الجزء | الملف | الحالة |
| --- | --- | --- |
| ثوابت البرنامج (77 نمط، قوائم، خرائط محارف) | `core/src/parse/regexes.rs` | مولّدة آليًا من بايثون، وكل الأنماط بتُبنى وتتطابق |
| `norm` / `_norm_ar` / `_cmp` / `remove_norm` | `core/src/parse/text.rs` | 39 حالة مطابقة |
| `parse_donor_text` + `rahma_pronoun` + `strip_titles` + `kin_title` + `fix_name_word` + `fix_ibn_spelling` + `expand_abbr_titles` + `canon_t1` | `core/src/parse/donor.rs` | 49 حالة مطابقة |
| `parse_txt_file` (استيراد TXT) | `core/src/lib.rs` | 2 اختبارات |
| `parse_start` (العدد/النوع/الغرض/النية/الباقي) | `core/src/parse/start.rs` | 22 حالة مطابقة |
| `join_split_start` + `join_late_purpose` + `find_cut` + `is_coop_text` + `is_phone_line` | `core/src/parse/block.rs` | 9 حالات مطابقة |
| `clean_text` + `canon_rahma` + `eat_with_to_an` + `split_messages` + `is_chatter_line` + `drop_chatter` + `is_start_line` + `is_cat_text` | `core/src/parse/message.rs` | 14 حالة مطابقة |
| `is_detail_line` + `is_paren_note` + `looks_like_sentence` + `process_start_leftover` + `remember_original_lines` + `restore_notes` + `restore_name_harakat` | `core/src/parse/notes.rs` | 81 حالة مطابقة |
| `split_dua_tail` + `split_comma_and` + `split_marhoum_and` + `child_paren_to_title` + `is_deceased_t1` + `child_hint` | `core/src/parse/donor_lines.rs` | 34 حالة مطابقة |
| `Corrections` + `correction_flags` + `_finalize_record_donors` | `core/src/parse/record.rs` | 13 حالة مطابقة |
| `first_name_key` + `memory_gender` + `name_gender` + `apply_title_agreement` + `Memory` | `core/src/parse/record.rs` | 43 حالة مطابقة |
| `Donor` + `deceased_kind` + `split_desc_titles` + `apply_deceased_policy` + `drop_redundant_rahma` | `core/src/parse/record.rs` | 28 حالة مطابقة |
| `is_multi_person` + `is_plural_title` + `gender_hint` + `rahim_suffix` | `core/src/parse/donor_extra.rs` | 51 حالة مطابقة |
| `_resolve_intention` | `core/src/parse/intent_extra.rs` | 20 حالة مطابقة |
| `_parse_record_header` + `phone_key` + `preamble_phone_keys` + `agent_phone_index` + `ParseSettings` | `core/src/parse/settings.rs` | 26 حالة مطابقة |
| `_make_donor_text_parser` + `process_donor_candidate` + `apply_donor_title_rules` + `append_parsed_donor` + `fix_child_title_typos` + `fuzzy_child_title` + `split_spouse_part` + `_name_after_pointer` | `core/src/parse/donor_parser.rs` | 60 حالة مطابقة |
| `_parse_record_post_lines` | `core/src/parse/post_lines.rs` | 45 حالة مطابقة |
| `pull_late_purpose_intention` | `core/src/parse/late.rs` | 15 حالة مطابقة |
| `assign_dua_intentions` + `_dua_to_field` | `core/src/parse/duo.rs` | 11 حالة مطابقة |
| `parse_record` (كامل) | `core/src/parse/record_parse.rs` | 20 سجل مطابق |
| `parse_block_records` + `rescue_donors` + `parse_all` | `core/src/parse/all.rs` | 21 لصقة واتساب كاملة مطابقة |
| `fix_intention` + `canon_intention_item` + `pick_dua_intentions` + `is_dua_text` + `strip_recipient` + `is_intention_line` + `split_intentions` + `clean_intention_clause` + `thanks_intention` + `is_location_line` + `tidy_side` + `decide_coop_first` + `resolve_pre` | `core/src/parse/intent.rs` | 112 حالة مطابقة |

## اللي لسه

0. الباقي كله متقاس على `core/tests/fixtures/parse_all.json` (مخرجات 21 نص واتساب كامل):
   `_make_donor_text_parser` (4302) ثم `_parse_record_post_lines` (4671) ثم
   `pull_late_purpose_intention` (4909) و`assign_dua_intentions` (4978) ثم `parse_record` (5040)
   ثم `parse_block_records` (5248) و`rescue_donors` (5268) و`parse_all` (5369).
   `RecordCtx` + `note_add` + `int_new`/`int_cont` جاهزين في `core/src/parse/ctx.rs`.
1. `_make_donor_text_parser` (4302) و`_parse_record_post_lines` (4671) و`pull_late_purpose_intention`
   (4909) و`assign_dua_intentions` (4978) و`parse_record` (5040) - دول القلب الباقي.

1. `find_cut` (3632) و`remember_original_lines` (بيحفظ السطور الأصلية لـ `restore_name_harakat`).
2. `parse_block_records` (5248) + `parse_record` (5040) + `_parse_record_header` + `_make_donor_text_parser` + `_parse_record_post_lines` + `pull_late_purpose_intention` + `assign_dua_intentions` + `_resolve_intention` + `_finalize_record_donors` + `restore_notes`.
3. `parse_record` (5040): أكبر جزء، state machine للملاحظات والنية والمتبرعين، ويعتمد على
   `process_start_leftover`، `is_detail_line`، `NOTE_FIXES`، `MEMORY`، `_parse_record_header`،
   `resolve_pre`، `decide_coop_first`، `split_intentions`، `clean_intention_clause`.
4. `parse_all` (5369): التجميع + الاستبعاد + `rescue_donors` + `apply_memory_hints` + `restore_name_harakat`.
5. بعد كده: توصيله بأمر Tauri في تبويب تهيئة بدل مسار TXT الحالي.

## إزاي تكمل

- سكربتات التوليد: `tools/parity/gen_consts.py` (الثوابت)، `gen_fixtures.py` (نصوص واتساب كاملة)،
  `gen_donor_fixtures.py` (سطور متبرعين)، `gen_text_fixtures.py` (طبقة النص).
- تشغيل الاختبارات محليًا: `cd core && cargo test` (أدوات Rust في `/downloads/.cargo`).
- المقارنة بتقرا مخرجات بايثون من الملفات، فمش محتاجة بايثون وقت الاختبار.
