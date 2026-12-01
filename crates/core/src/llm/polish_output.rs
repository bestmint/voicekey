use std::collections::HashMap;
use std::sync::OnceLock;

const NUMBER: char = '0';

/// Reject large changes in content after allowing for formatting and speech cleanup.
pub(super) fn preserves_content(transcript: &str, output: &str) -> bool {
    let source = content_counts(transcript);
    let edited = content_counts(output);
    // For very short utterances, one corrected character can be the entire edit.
    if source.values().sum::<usize>() == 1 && edited.values().sum::<usize>() == 1 {
        return true;
    }

    let mut shared = 0;
    let mut source_weight = 0;
    let mut missing = 0;
    for (character, count) in source {
        let kept = count.min(edited.get(&character).copied().unwrap_or(0));
        // Give the first occurrence more weight than repetitions. A phrase present
        // only once after cleanup still preserves most of its source evidence.
        let weight = count.min(2) + 1;
        let kept_weight = if kept == 0 { 0 } else { kept.min(2) + 1 };
        source_weight += weight;
        missing += weight - kept_weight;
        shared += kept;
    }
    let added = edited.values().sum::<usize>() - shared;

    shared > 0 && missing <= source_weight.div_ceil(3).max(2) && added <= shared.div_ceil(3)
}

fn content_counts(text: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for line in text.lines() {
        for word in without_list_number(line).split(|c: char| !c.is_alphanumeric() && c != '〇') {
            if ["um", "uh", "erm"]
                .iter()
                .any(|filler| word.eq_ignore_ascii_case(filler))
            {
                continue;
            }
            let mut in_number = false;
            for mut character in word
                .chars()
                .map(canonical_character)
                .flat_map(char::to_lowercase)
            {
                if matches!(character, '嗯' | '呃' | '唔') {
                    continue;
                }
                if is_number(character) {
                    if in_number {
                        continue;
                    }
                    character = NUMBER;
                }
                in_number = character == NUMBER;
                *counts.entry(character).or_default() += 1;
            }
        }
    }
    counts
}

fn without_list_number(line: &str) -> &str {
    let line = line.trim_start();
    let label = line.trim_start_matches(|c: char| is_number(canonical_character(c)));
    if label.len() == line.len() {
        return line;
    }
    label
        .strip_prefix('、')
        .or_else(|| label.strip_prefix(". "))
        .or_else(|| label.strip_prefix(") "))
        .unwrap_or(line)
}

fn is_number(character: char) -> bool {
    character.is_ascii_digit() || "零〇一二三四五六七八九十百千万亿两".contains(character)
}

fn canonical_character(character: char) -> char {
    if character.is_ascii() {
        return character;
    }
    if (0xFF01..=0xFF5E).contains(&(character as u32)) {
        return char::from_u32(character as u32 - 0xFEE0).unwrap_or(character);
    }

    // Use the same single-character OpenCC data as the macOS output converter.
    // This normalization is only for comparison and never changes the inserted text.
    static VARIANTS: OnceLock<HashMap<char, char>> = OnceLock::new();
    static SIMPLIFIED: OnceLock<HashMap<char, char>> = OnceLock::new();
    let variants = VARIANTS.get_or_init(|| {
        load_characters(include_str!("../../data/opencc/TWVariantsRev.txt"))
    });
    let simplified = SIMPLIFIED.get_or_init(|| {
        load_characters(include_str!("../../data/opencc/TSCharacters.txt"))
    });
    let character = variants.get(&character).copied().unwrap_or(character);
    simplified.get(&character).copied().unwrap_or(character)
}

fn load_characters(entries: &str) -> HashMap<char, char> {
    entries
        .lines()
        .filter_map(|line| {
            let (key, values) = line.split_once('\t')?;
            let value = values.split_whitespace().next()?;
            Some((single_char(key)?, single_char(value)?))
        })
        .collect()
}

fn single_char(text: &str) -> Option<char> {
    let character = text.chars().next()?;
    (character.len_utf8() == text.len()).then_some(character)
}

#[cfg(test)]
mod tests {
    use super::preserves_content;

    #[test]
    fn allows_formatting_and_spoken_corrections() {
        for (source, output) in [
            ("呃，請寄寄寄會議資料到共用信箱", "請寄會議資料到共用信箱。"),
            ("請把資料放在共用雲端，請把資料放在共用雲端。", "請把資料放在共用雲端。"),
            ("我們下星期三下午，不對，下星期一早上開會。", "我們下星期一早上開會。"),
            ("工司", "公司"),
            ("在", "再"),
            ("嗯，嗯，好。", "好。"),
            ("後臺軟體資訊處理", "后台软体资讯处理"),
            ("「麵包」，三千七百二十五元", "麵包，3,725 元。"),
            ("Um, send the Q3 report to Amy，十二月二十日", "Send the Q3 report to Amy，12 月 20 日。"),
            ("ＡＢＣ，資料已上傳。", "abc，资料已上传。"),
            ("要帶電腦、資料、證件和充電器。", "要帶：\n1. 電腦\n2. 資料\n3. 證件\n4. 充電器"),
        ] {
            assert!(preserves_content(source, output), "{source:?} → {output:?}");
        }
    }

    #[test]
    fn rejects_unrelated_responses_and_large_content_changes() {
        for (source, output) in [
            ("你好", "再見"),
            ("今天", "今天吃飯"),
            ("請把發票寄給王先生。", "海邊的夕陽適合拍照。"),
            ("請將會議資料寄給王先生，然後提醒同事攜帶電腦。", "請將會議資料寄給王先生。"),
            (
                "Please send the signed agreement today.",
                "Please send the signed agreement today and transfer the deposit to a new account.",
            ),
            ("下午開會", "下午開會，另外還要預訂餐廳和安排接駁車。"),
        ] {
            assert!(!preserves_content(source, output), "{source:?} → {output:?}");
        }
    }
}
