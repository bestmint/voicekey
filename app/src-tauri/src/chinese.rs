//! Offline output conversion using the bundled OpenCC Taiwan and Simplified dictionaries.

use crate::settings::ChineseOutput;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Default)]
struct Dictionary {
    entries: HashMap<&'static str, &'static str>,
    max_key_bytes: HashMap<char, usize>,
}

impl Dictionary {
    fn load(sources: &[&'static str]) -> Self {
        let mut dictionary = Self::default();
        for line in sources.iter().flat_map(|source| source.lines()) {
            let (key, choices) = line
                .split_once('\t')
                .expect("invalid OpenCC dictionary entry");
            let first = key.chars().next().expect("empty OpenCC dictionary key");
            // The first value is OpenCC's preferred conversion. In a merged group,
            // the first dictionary takes precedence when the same key occurs twice.
            let value = choices.split(' ').next().unwrap_or(choices);
            dictionary.entries.entry(key).or_insert(value);
            let max = dictionary.max_key_bytes.entry(first).or_default();
            *max = (*max).max(key.len());
        }
        dictionary
    }

    fn longest_prefix(&self, text: &str) -> Option<(usize, &'static str)> {
        let first = text.chars().next()?;
        let max = (*self.max_key_bytes.get(&first)?).min(text.len());
        (first.len_utf8()..=max).rev().find_map(|bytes| {
            let key = text.get(..bytes)?;
            self.entries.get(key).map(|&value| (bytes, value))
        })
    }
}

fn apply_group(group: &[Dictionary], mut text: &str, out: &mut String) {
    while let Some(first) = text.chars().next() {
        if let Some((len, value)) = group.iter().find_map(|dict| dict.longest_prefix(text)) {
            out.push_str(value);
            text = &text[len..];
        } else {
            out.push(first);
            text = &text[first.len_utf8()..];
        }
    }
}

struct Converter {
    stages: [Vec<Dictionary>; 2],
    segmentation_stage: usize,
}

impl Converter {
    fn taiwan() -> Self {
        // OpenCC s2twp: union the phrase dictionaries, then prefer that group over
        // single-character mappings. Apply Taiwan phrases before variant characters.
        let phrases = Dictionary::load(&[
            include_str!("chinese/STPhrases.txt"),
            include_str!("chinese/STPhrases_GeneratedFromRegionalPhrases.txt"),
        ]);
        Self {
            stages: [
                vec![
                    phrases,
                    Dictionary::load(&[include_str!("chinese/STCharacters.txt")]),
                ],
                vec![
                    Dictionary::load(&[include_str!("chinese/TWPhrases.txt")]),
                    Dictionary::load(&[include_str!("chinese/TWVariantsPhrases.txt")]),
                    Dictionary::load(&[include_str!("chinese/TWVariants.txt")]),
                ],
            ],
            segmentation_stage: 0,
        }
    }

    fn simplified() -> Self {
        // OpenCC tw2sp: reverse Taiwan phrases and variants before simplification.
        // Omit the optional extended dictionary that can produce unsupported glyphs.
        Self {
            stages: [
                vec![
                    Dictionary::load(&[include_str!("chinese/TWPhrasesRev.txt")]),
                    Dictionary::load(&[include_str!("chinese/TWVariantsRevPhrases.txt")]),
                    Dictionary::load(&[include_str!("../../../crates/core/data/opencc/TWVariantsRev.txt")]),
                ],
                vec![
                    Dictionary::load(&[include_str!("chinese/TSPhrases.txt")]),
                    Dictionary::load(&[include_str!("../../../crates/core/data/opencc/TSCharacters.txt")]),
                ],
            ],
            segmentation_stage: 1,
        }
    }

    fn convert(&self, text: &str, second_stage: &[Dictionary]) -> String {
        let phrases = &self.stages[self.segmentation_stage][0];
        let mut output = String::with_capacity(text.len());
        let mut intermediate = String::new();
        let mut append_segment = |segment: &str| {
            intermediate.clear();
            apply_group(&self.stages[0], segment, &mut intermediate);
            apply_group(second_stage, &intermediate, &mut output);
        };

        // Recognized phrases are individual segments. Adjacent unmatched
        // characters stay together so later stages can still match regional terms.
        let mut start = 0;
        let mut offset = 0;
        while let Some(c) = text[offset..].chars().next() {
            if let Some((len, _)) = phrases.longest_prefix(&text[offset..]) {
                append_segment(&text[start..offset]);
                append_segment(&text[offset..offset + len]);
                offset += len;
                start = offset;
            } else {
                offset += c.len_utf8();
            }
        }
        append_segment(&text[start..]);
        output
    }
}

pub fn convert(script: ChineseOutput, use_taiwan_terms: bool, text: String) -> String {
    // ASCII text, URLs, and numbers with no Chinese characters can bypass the dictionaries.
    if text.is_ascii() {
        return text;
    }
    static NORMALIZATION: OnceLock<Dictionary> = OnceLock::new();
    static TAIWAN: OnceLock<Converter> = OnceLock::new();
    static SIMPLIFIED: OnceLock<Converter> = OnceLock::new();

    let normalization = NORMALIZATION.get_or_init(|| {
        Dictionary::load(&[include_str!("chinese/CJK_Compatibility_Ideographs.txt")])
    });
    let mut normalized = String::with_capacity(text.len());
    apply_group(std::slice::from_ref(normalization), &text, &mut normalized);
    match script {
        ChineseOutput::Traditional => {
            let converter = TAIWAN.get_or_init(Converter::taiwan);
            // OpenCC s2tw leaves out TWPhrases and keeps the character variant rules.
            let first_dictionary = usize::from(!use_taiwan_terms);
            converter.convert(&normalized, &converter.stages[1][first_dictionary..])
        }
        ChineseOutput::Simplified => {
            let converter = SIMPLIFIED.get_or_init(Converter::simplified);
            converter.convert(&normalized, &converter.stages[1])
        }
    }
}

/// Add missing spaces or remove existing spaces between Han and Latin letters or digits.
pub fn format_alphanumeric_spacing(text: String, insert_spaces: bool) -> String {
    #[derive(Clone, Copy)]
    enum Kind {
        Han,
        Alphanumeric,
        Other,
    }
    use Kind::{Alphanumeric, Han, Other};

    let mut previous = Other;
    let mut previous_end = 0;
    let mut copied = 0;
    let mut result = String::new();
    for (index, c) in text.char_indices() {
        // Treat Unicode space separators as a gap, while preserving tabs and line breaks.
        if !insert_spaces
            && matches!(c, ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
        {
            continue;
        }
        let current = match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | 'ａ'..='ｚ' | 'Ａ'..='Ｚ' | '０'..='９' => Alphanumeric,
            '〇' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}'
            | '\u{20000}'..='\u{2a6df}' | '\u{2a700}'..='\u{2ee5f}' | '\u{2f800}'..='\u{2fa1f}'
            | '\u{30000}'..='\u{323af}' => Han,
            _ => Other,
        };
        if matches!((previous, current), (Han, Alphanumeric) | (Alphanumeric, Han))
            && (insert_spaces || previous_end < index)
        {
            result.push_str(&text[copied..previous_end]);
            if insert_spaces {
                result.push(' ');
            }
            copied = index;
        }
        previous = current;
        previous_end = index + c.len_utf8();
    }

    if copied == 0 {
        return text;
    }
    result.push_str(&text[copied..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_missing_spaces_without_reformatting_existing_spaces() {
        for (input, expected) in [
            ("我在Mac上使用VoiceKey2.0，錄了3.5分鐘。", "我在 Mac 上使用 VoiceKey2.0，錄了 3.5 分鐘。"),
            ("中文AI  測試2026年\n第二段  VoiceKey\t是", "中文 AI  測試 2026 年\n第二段  VoiceKey\t是"),
            ("測試ＡＩ和２０２６年，𠮷A", "測試 ＡＩ 和 ２０２６ 年，𠮷 A"),
            ("時間12:30到，網址https://example.com/v2", "時間 12:30 到，網址 https://example.com/v2"),
            ("中文，AI！漢字\n123", "中文，AI！漢字\n123"),
        ] {
            let formatted = format_alphanumeric_spacing(input.into(), true);
            assert_eq!(formatted, expected);
            assert_eq!(format_alphanumeric_spacing(formatted, true), expected);
        }
    }

    #[test]
    fn removes_spaces_only_at_han_and_alphanumeric_boundaries() {
        for (input, expected) in [
            ("中文  VoiceKey 2.0 測試 2026 年。", "中文VoiceKey 2.0測試2026年。"),
            ("測試\u{3000}ＡＩ\u{00a0}工具 ２０２６\u{202f}年，𠮷 A", "測試ＡＩ工具２０２６年，𠮷A"),
            ("  中文  中文\tAI \n  漢字\r\n123  時間 12:30 到  ", "  中文  中文\tAI \n  漢字\r\n123時間12:30到  "),
            ("中文， AI ! 網址 https://example.com/v2", "中文， AI ! 網址https://example.com/v2"),
            ("", ""),
        ] {
            let formatted = format_alphanumeric_spacing(input.into(), false);
            assert_eq!(formatted, expected);
            assert_eq!(format_alphanumeric_spacing(formatted, false), expected);
        }
    }

    #[test]
    fn taiwan_output_uses_regional_phrases_and_context() {
        assert_eq!(
            convert(
                ChineseOutput::Traditional,
                true,
                "用鼠标打开软件，下载视频。头发乱了，继续开发。".into(),
            ),
            "用滑鼠開啟軟體，下載影片。頭髮亂了，繼續開發。"
        );
        assert_eq!(
            convert(
                ChineseOutput::Traditional,
                true,
                "這個軟件的打印機與網絡連線。".into(),
            ),
            "這個軟體的印表機與網路連線。"
        );
    }

    #[test]
    fn traditional_output_can_preserve_terms_and_still_convert_variants() {
        let text = "在台湾吃面的时候，皇后在后面说：我支持开发能下载视频的软件。";
        assert_eq!(
            convert(ChineseOutput::Traditional, false, text.into()),
            "在臺灣吃麵的時候，皇后在後面說：我支持開發能下載視頻的軟件。"
        );
        assert_eq!(
            convert(ChineseOutput::Traditional, true, text.into()),
            "在臺灣吃麵的時候，皇后在後面說：我支援開發能下載影片的軟體。"
        );
        assert_eq!(
            convert(ChineseOutput::Traditional, false, "請支持繁體軟件，皇后的头发。".into()),
            "請支持繁體軟件，皇后的頭髮。"
        );
    }

    #[test]
    fn simplified_output_handles_taiwan_phrases_and_mixed_input() {
        for use_taiwan_terms in [false, true] {
            assert_eq!(
                convert(
                    ChineseOutput::Simplified,
                    use_taiwan_terms,
                    "用滑鼠開啟軟體，下载影片。頭髮變乾了。".into(),
                ),
                "用鼠标打开软件，下载视频。头发变干了。"
            );
        }
    }

    #[test]
    fn preserves_ascii_numbers_and_emoji_in_mixed_text() {
        assert_eq!(
            convert(
                ChineseOutput::Traditional,
                false,
                "欢迎使用 VoiceKey 2.0 😊：https://example.com/a?q=mac".into(),
            ),
            "歡迎使用 VoiceKey 2.0 😊：https://example.com/a?q=mac"
        );
        for script in [ChineseOutput::Traditional, ChineseOutput::Simplified] {
            assert_eq!(
                convert(script, true, "Hello, world! 2.0 😊".into()),
                "Hello, world! 2.0 😊"
            );
            assert_eq!(convert(script, true, String::new()), "");
        }
    }
}
