// hoyukey-core: Native Rust Vietnamese IME Engine

use std::collections::HashMap;

use crate::config::{InputMethod, TypingConfig};
use crate::delta::compute_minimal_delta;
use crate::phonotactics::{is_valid_cvc_spelling, is_valid_vietnamese_phonotactics};
use crate::vietnamese::Tone;

#[derive(Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Phím được truyền đi tự nhiên không cần can thiệp
    PassThrough,
    /// Chặn phím gốc, gửi N phím Backspace và gõ chuỗi thay thế
    Transform {
        backspaces: usize,
        text: String,
    },
    /// Chặn phím gốc, gửi Delete xóa đuôi, Backspace xóa đầu và gõ chuỗi thay thế
    TransformCaret {
        deletes: usize,
        backspaces: usize,
        text: String,
    },
    /// Đặt lại buffer từ
    Reset,
    /// Xử lý phím Backspace
    Backspace,
}

#[derive(Clone, Debug)]
pub struct TypedWord {
    pub word: String,
    pub raw: String,
    pub transformed: bool,
    pub was_line_start: bool,
    pub was_sentence_start: bool,
    pub spaces_after: usize,
}

#[derive(Clone, Debug)]
pub struct EngineStep {
    pub display_word: String,
    pub raw_keys: String,
    pub has_transformed: bool,
}

// --- Native Key-Rule & Transformation Engine ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EffectType {
    Appending,
    Mark,
    Tone,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharMark {
    None = 0,
    Hat = 1,
    Breve = 2,
    Horn = 3,
    Dash = 4,
    Raw = 5,
}

#[derive(Debug, Clone)]
struct KeyRule {
    key: char,
    effect: u8,
    effect_type: EffectType,
    effect_on: char,
    result: char,
    appended_rules: Vec<KeyRule>,
}

impl Default for KeyRule {
    fn default() -> Self {
        Self {
            key: '\0',
            effect: 0,
            effect_type: EffectType::Appending,
            effect_on: '\0',
            result: '\0',
            appended_rules: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
struct KeyStroke {
    id: u64,
    rule: KeyRule,
    target: Option<u64>,
    is_upper_case: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderMode {
    Vietnamese,
    English,
    VietnameseLowerToneless,
    VietnameseLowerPlain,
    EnglishLowerPlain,
    TonelessLower,
}

const VOWEL_TABLE: &[char] = &[
    'a', 'à', 'á', 'ả', 'ã', 'ạ',
    'ă', 'ằ', 'ắ', 'ẳ', 'ẵ', 'ặ',
    'â', 'ầ', 'ấ', 'ẩ', 'ẫ', 'ậ',
    'e', 'è', 'é', 'ẻ', 'ẽ', 'ẹ',
    'ê', 'ề', 'ế', 'ể', 'ễ', 'ệ',
    'i', 'ì', 'í', 'ỉ', 'ĩ', 'ị',
    'o', 'ò', 'ó', 'ỏ', 'õ', 'ọ',
    'ô', 'ồ', 'ố', 'ổ', 'ỗ', 'ộ',
    'ơ', 'ờ', 'ớ', 'ở', 'ỡ', 'ợ',
    'u', 'ù', 'ú', 'ủ', 'ũ', 'ụ',
    'ư', 'ừ', 'ứ', 'ử', 'ữ', 'ự',
    'y', 'ỳ', 'ý', 'ỷ', 'ỹ', 'ỵ',
];

#[inline]
fn tone_to_idx(tone: Tone) -> u8 {
    match tone {
        Tone::None => 0,
        Tone::Grave => 1,
        Tone::Acute => 2,
        Tone::Hook => 3,
        Tone::Tilde => 4,
        Tone::Dot => 5,
    }
}

#[inline]
fn idx_to_tone(idx: u8) -> Tone {
    match idx {
        1 => Tone::Grave,
        2 => Tone::Acute,
        3 => Tone::Hook,
        4 => Tone::Tilde,
        5 => Tone::Dot,
        _ => Tone::None,
    }
}

fn find_vowel_pos(c: char) -> Option<usize> {
    VOWEL_TABLE.iter().position(|&v| v == c)
}

fn is_viet_vowel(c: char) -> bool {
    find_vowel_pos(c).is_some()
}

fn char_tone(c: char) -> Tone {
    match find_vowel_pos(c) {
        Some(pos) => idx_to_tone((pos % 6) as u8),
        None => Tone::None,
    }
}

fn set_char_tone(c: char, tone_idx: u8) -> char {
    if let Some(pos) = find_vowel_pos(c) {
        let cur = (pos % 6) as isize;
        let new_pos = (pos as isize + (tone_idx as isize - cur)) as usize;
        VOWEL_TABLE[new_pos]
    } else {
        c
    }
}

fn mark_family_table(c: char) -> Option<[char; 5]> {
    match c {
        'a' | 'â' | 'ă' => Some(['a', 'â', 'ă', '_', '_']),
        'e' | 'ê' => Some(['e', 'ê', '_', '_', '_']),
        'o' | 'ô' | 'ơ' => Some(['o', 'ô', '_', 'ơ', '_']),
        'u' | 'ư' => Some(['u', '_', '_', 'ư', '_']),
        'd' | 'đ' => Some(['d', '_', '_', '_', 'đ']),
        _ => None,
    }
}

fn set_toneless_mark(c: char, mark: u8) -> char {
    if let Some(arr) = mark_family_table(c) {
        let idx = mark as usize;
        if idx < arr.len() && arr[idx] != '_' {
            return arr[idx];
        }
    }
    c
}

fn set_char_mark(c: char, mark: u8) -> char {
    let t = tone_to_idx(char_tone(c));
    let base = set_char_tone(c, 0);
    let marked = set_toneless_mark(base, mark);
    set_char_tone(marked, t)
}

fn char_mark(c: char) -> Option<CharMark> {
    mark_family_table(c).and_then(|arr| arr.iter().position(|&v| v == c)).map(|p| match p {
        0 => CharMark::None,
        1 => CharMark::Hat,
        2 => CharMark::Breve,
        3 => CharMark::Horn,
        4 => CharMark::Dash,
        _ => CharMark::Raw,
    })
}

fn to_lower_char(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn to_upper_char(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MethodKind {
    Telex,
    TelexSimple,
    Vni,
}

#[derive(Debug, Clone)]
struct RuleSet {
    kind: MethodKind,
    rules: Vec<KeyRule>,
    super_keys: Vec<char>,
    keys: Vec<char>,
}

impl RuleSet {
    fn for_method(kind: MethodKind) -> Self {
        let defs: &[(&str, &str)] = match kind {
            MethodKind::TelexSimple => &[
                ("z", "XoaDauThanh"),
                ("s", "DauSac"),
                ("f", "DauHuyen"),
                ("r", "DauHoi"),
                ("x", "DauNga"),
                ("j", "DauNang"),
                ("a", "A_Â"),
                ("e", "E_Ê"),
                ("o", "O_Ô"),
                ("w", "UOA_ƯƠĂ"),
                ("d", "D_Đ"),
            ],
            MethodKind::Telex => &[
                ("z", "XoaDauThanh"),
                ("s", "DauSac"),
                ("f", "DauHuyen"),
                ("r", "DauHoi"),
                ("x", "DauNga"),
                ("j", "DauNang"),
                ("a", "A_Â"),
                ("e", "E_Ê"),
                ("o", "O_Ô"),
                ("w", "UOA_ƯƠĂ__Ư"),
                ("d", "D_Đ"),
                ("]", "__ư"),
                ("[", "__ơ"),
                ("}", "_Ư"),
                ("{", "_Ơ"),
            ],
            MethodKind::Vni => &[
                ("0", "XoaDauThanh"),
                ("1", "DauSac"),
                ("2", "DauHuyen"),
                ("3", "DauHoi"),
                ("4", "DauNga"),
                ("5", "DauNang"),
                ("6", "AEO_ÂÊÔ"),
                ("7", "UO_ƯƠ"),
                ("8", "A_Ă"),
                ("9", "D_Đ"),
            ],
        };

        let mut rules = Vec::new();
        let mut super_keys = Vec::new();
        let mut keys = Vec::new();

        for &(k_str, spec) in defs {
            let Some(k) = k_str.chars().next() else {
                continue;
            };
            rules.extend(parse_rule_spec(k, spec));
            if spec.to_lowercase().contains("uo") {
                super_keys.push(k);
            }
            keys.push(k);
        }

        Self {
            kind,
            rules,
            super_keys,
            keys,
        }
    }

    fn applicable_rules(&self, key: char) -> Vec<KeyRule> {
        let lower = to_lower_char(key);
        self.rules.iter().filter(|r| r.key == lower).cloned().collect()
    }

    fn can_process_key(&self, lower_key: char) -> bool {
        if lower_key.is_ascii_alphabetic() || self.keys.contains(&lower_key) {
            return true;
        }
        if is_word_boundary(lower_key) || lower_key.is_ascii_digit() {
            return false;
        }
        char_tone(lower_key) != Tone::None || lower_key != set_toneless_mark(lower_key, 0)
    }
}

fn parse_rule_spec(key: char, spec: &str) -> Vec<KeyRule> {
    let tone = match spec {
        "XoaDauThanh" => Some(Tone::None),
        "DauSac" => Some(Tone::Acute),
        "DauHuyen" => Some(Tone::Grave),
        "DauNga" => Some(Tone::Tilde),
        "DauNang" => Some(Tone::Dot),
        "DauHoi" => Some(Tone::Hook),
        _ => None,
    };
    if let Some(t) = tone {
        return vec![KeyRule {
            key,
            effect_type: EffectType::Tone,
            effect: tone_to_idx(t),
            ..Default::default()
        }];
    }

    let mut rules = Vec::new();
    let lower = spec.to_lowercase();
    if let Some(us) = lower.find('_') {
        let p1 = &lower[..us];
        let rest = &lower[us + 1..];
        let mut p2_end = 0;
        for (idx, c) in rest.char_indices() {
            if c.is_alphabetic() {
                p2_end = idx + c.len_utf8();
            } else {
                break;
            }
        }
        if !p1.is_empty() && p1.chars().all(|c| c.is_ascii_alphabetic()) && p2_end > 0 {
            let p2 = &rest[..p2_end];
            let p3 = &rest[p2_end..];
            let eff_ons: Vec<char> = p1.chars().collect();
            let results: Vec<char> = p2.chars().collect();
            for (i, &eo) in eff_ons.iter().enumerate() {
                if i >= results.len() {
                    break;
                }
                let Some(mark) = char_mark(results[i]) else {
                    continue;
                };
                if let Some(family) = mark_family_table(eo) {
                    for chr in family.into_iter().filter(|&c| c != '_') {
                        if chr == results[i] {
                            rules.push(KeyRule {
                                key,
                                effect_type: EffectType::Mark,
                                effect: 0,
                                effect_on: results[i],
                                result: eo,
                                appended_rules: Vec::new(),
                            });
                        } else if is_viet_vowel(chr) {
                            for t in 0..=5u8 {
                                rules.push(KeyRule {
                                    key,
                                    effect_type: EffectType::Mark,
                                    effect_on: set_char_tone(chr, t),
                                    effect: mark as u8,
                                    result: set_char_tone(results[i], t),
                                    appended_rules: Vec::new(),
                                });
                            }
                        } else {
                            rules.push(KeyRule {
                                key,
                                effect_type: EffectType::Mark,
                                effect_on: chr,
                                effect: mark as u8,
                                result: results[i],
                                appended_rules: Vec::new(),
                            });
                        }
                    }
                }
            }
            if let Some(app) = parse_appending_rule(key, p3) {
                rules.push(app);
            }
            return rules;
        }
    }

    if let Some(app) = parse_appending_rule(key, spec) {
        rules.push(app);
    }
    rules
}

fn parse_appending_rule(key: char, val: &str) -> Option<KeyRule> {
    let rest = val.strip_prefix("__").or_else(|| val.strip_prefix('_'))?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_alphabetic()) {
        return None;
    }
    let chars: Vec<char> = rest.chars().collect();
    let mut rule = KeyRule {
        key,
        effect_type: EffectType::Appending,
        effect: 0,
        effect_on: chars[0],
        result: chars[0],
        appended_rules: Vec::new(),
    };
    for &c in &chars[1..] {
        rule.appended_rules.push(KeyRule {
            key,
            effect_type: EffectType::Appending,
            effect: 0,
            effect_on: c,
            result: c,
            appended_rules: Vec::new(),
        });
    }
    Some(rule)
}

fn render_chars(strokes: &[KeyStroke], mode: RenderMode) -> Vec<char> {
    let mut out = Vec::new();
    let mut mods: HashMap<u64, Vec<&KeyStroke>> = HashMap::new();
    let mut base_strokes: Vec<&KeyStroke> = Vec::new();

    let is_english = matches!(mode, RenderMode::English | RenderMode::EnglishLowerPlain);
    for s in strokes {
        if is_english {
            if s.rule.key != '\0' {
                base_strokes.push(s);
            }
        } else if s.rule.effect_type == EffectType::Appending {
            if s.rule.key != '\0' {
                base_strokes.push(s);
            }
        } else if let Some(tid) = s.target {
            mods.entry(tid).or_default().push(s);
        }
    }

    for bs in base_strokes {
        let mut ch = if is_english {
            bs.rule.key
        } else {
            let mut c = bs.rule.effect_on;
            if let Some(list) = mods.get(&bs.id) {
                for m in list {
                    match m.rule.effect_type {
                        EffectType::Mark => {
                            if m.rule.effect == CharMark::Raw as u8 {
                                c = bs.rule.key;
                            } else {
                                c = set_char_mark(c, m.rule.effect);
                            }
                        }
                        EffectType::Tone => {
                            c = set_char_tone(c, m.rule.effect);
                        }
                        EffectType::Appending => {}
                    }
                }
            }
            c
        };

        match mode {
            RenderMode::Vietnamese => {
                if bs.is_upper_case {
                    ch = to_upper_char(ch);
                }
            }
            RenderMode::English => {
                if bs.is_upper_case {
                    ch = to_upper_char(ch);
                }
            }
            RenderMode::VietnameseLowerToneless => {
                ch = to_lower_char(set_char_tone(ch, 0));
            }
            RenderMode::VietnameseLowerPlain => {
                ch = to_lower_char(set_char_mark(set_char_tone(ch, 0), 0));
            }
            RenderMode::EnglishLowerPlain => {
                ch = to_lower_char(set_char_mark(set_char_tone(ch, 0), 0));
            }
            RenderMode::TonelessLower => {
                ch = to_lower_char(set_char_tone(ch, 0));
            }
        }
        out.push(ch);
    }

    out
}

fn render_string(strokes: &[KeyStroke], mode: RenderMode) -> String {
    render_chars(strokes, mode).into_iter().collect()
}

fn split_atomic(strokes: &[KeyStroke], last_is_vowel: bool) -> (Vec<KeyStroke>, Vec<KeyStroke>) {
    let mut split = 0;
    for i in (0..strokes.len()).rev() {
        let s = &strokes[i];
        if s.target.is_none() && last_is_vowel != is_viet_vowel(s.rule.result) {
            split = i + 1;
            break;
        }
    }
    (strokes[..split].to_vec(), strokes[split..].to_vec())
}

fn split_cvc(strokes: &[KeyStroke]) -> (Vec<KeyStroke>, Vec<KeyStroke>, Vec<KeyStroke>) {
    let mut mods: HashMap<u64, Vec<KeyStroke>> = HashMap::new();
    let mut bases = Vec::new();
    for s in strokes {
        if let Some(tid) = s.target {
            mods.entry(tid).or_default().push(s.clone());
        } else {
            bases.push(s.clone());
        }
    }

    let (head, mut lc) = split_atomic(&bases, false);
    let (mut fc, mut vo) = split_atomic(&head, true);
    if !lc.is_empty() && vo.is_empty() && fc.is_empty() {
        fc = lc;
        vo = Vec::new();
        lc = Vec::new();
    }

    if fc.len() == 1 && !vo.is_empty() {
        let f0 = fc[0].rule.result;
        let v0 = vo[0].rule.result;
        let is_gi = f0 == 'g'
            && v0 == 'i'
            && vo.len() > 1
            && !(vo[1].rule.result == 'e' && !lc.is_empty());
        let is_qu = f0 == 'q' && v0 == 'u';
        if is_gi || is_qu {
            fc.push(vo.remove(0));
        }
    }

    let attach = |part: &mut Vec<KeyStroke>| {
        let ids: Vec<u64> = part.iter().map(|s| s.id).collect();
        for id in ids {
            if let Some(list) = mods.get(&id) {
                part.extend(list.iter().cloned());
            }
        }
    };
    attach(&mut fc);
    attach(&mut vo);
    attach(&mut lc);
    (fc, vo, lc)
}

fn tone_valid_with_coda(strokes: &[KeyStroke], tone: Tone) -> bool {
    if matches!(tone, Tone::None | Tone::Acute | Tone::Dot) {
        return true;
    }
    let (_, _, lc) = split_cvc(strokes);
    if lc.is_empty() {
        return true;
    }
    let coda = render_string(&lc, RenderMode::EnglishLowerPlain);
    !matches!(coda.as_str(), "c" | "k" | "p" | "t" | "ch")
}

fn is_syllable_valid(strokes: &[KeyStroke], full_complete: bool) -> bool {
    if strokes.len() <= 1 {
        return true;
    }
    for s in strokes.iter().rev() {
        if s.rule.effect_type == EffectType::Tone {
            if !tone_valid_with_coda(strokes, idx_to_tone(s.rule.effect)) {
                return false;
            }
            break;
        }
    }
    let (fc, vo, lc) = split_cvc(strokes);
    is_valid_cvc_spelling(
        &render_string(&fc, RenderMode::VietnameseLowerToneless),
        &render_string(&vo, RenderMode::VietnameseLowerToneless),
        &render_string(&lc, RenderMode::VietnameseLowerToneless),
        full_complete,
    )
}

fn find_tone_target(strokes: &[KeyStroke], modern_tone: bool) -> Option<u64> {
    if strokes.is_empty() {
        return None;
    }
    let (_, vo, lc) = split_cvc(strokes);
    let vowels: Vec<&KeyStroke> = vo
        .iter()
        .filter(|s| s.rule.effect_type == EffectType::Appending)
        .collect();
    if vowels.len() == 1 {
        return Some(vowels[0].id);
    }
    if vowels.len() == 2 && !modern_tone {
        // Kiểu cũ (EstdToneStyle): ưu tiên 'ơ', 'ê'; nếu không có âm cuối thì đặt ở nguyên âm đầu
        let mut target = None;
        for s in &vo {
            if s.rule.result == 'ơ' || s.rule.result == 'ê' {
                target = Some(s.target.unwrap_or(s.id));
            }
        }
        return target.or_else(|| {
            if !lc.is_empty() {
                Some(vowels[1].id)
            } else {
                Some(vowels[0].id)
            }
        });
    }
    if vowels.len() == 2 {
        if !lc.is_empty() {
            return Some(vowels[1].id);
        }
        let v_owned: Vec<KeyStroke> = vowels.iter().map(|&s| s.clone()).collect();
        let plain = render_string(&v_owned, RenderMode::EnglishLowerPlain);
        if matches!(plain.as_str(), "oa" | "oe" | "uy" | "ue" | "uo") {
            return Some(vowels[1].id);
        }
        return Some(vowels[0].id);
    }
    if vowels.len() == 3 {
        let v_owned: Vec<KeyStroke> = vowels.iter().map(|&s| s.clone()).collect();
        let plain = render_string(&v_owned, RenderMode::EnglishLowerPlain);
        if plain == "uye" {
            return Some(vowels[2].id);
        }
        return Some(vowels[1].id);
    }
    None
}

fn root_target_id(strokes: &[KeyStroke], s: &KeyStroke) -> u64 {
    let mut cur = s;
    while let Some(tid) = cur.target {
        if let Some(parent) = strokes.iter().find(|x| x.id == tid) {
            cur = parent;
        } else {
            break;
        }
    }
    cur.id
}

fn extract_last_word(strokes: &[KeyStroke], keys: &[char]) -> (Vec<KeyStroke>, Vec<KeyStroke>) {
    for i in (0..strokes.len()).rev() {
        let canvas = render_chars(&strokes[i..], RenderMode::VietnameseLowerPlain);
        if let Some(&c) = canvas.first() {
            if !c.is_ascii_alphabetic() && !keys.contains(&c) {
                if i == strokes.len() - 1 {
                    return (strokes.to_vec(), Vec::new());
                }
                return (strokes[..=i].to_vec(), strokes[i + 1..].to_vec());
            }
        }
    }
    (Vec::new(), strokes.to_vec())
}

fn extract_last_syllable(strokes: &[KeyStroke]) -> (Vec<KeyStroke>, Vec<KeyStroke>) {
    let (mut prev, last) = extract_last_word(strokes, &[]);
    let mut anchor = 0;
    for i in 0..last.len() {
        if !is_syllable_valid(&last[anchor..=i], false) {
            anchor = i;
        }
    }
    if anchor > 0 {
        prev.extend_from_slice(&last[..anchor]);
    }
    (prev, last[anchor..].to_vec())
}

fn find_target_rule(
    strokes: &[KeyStroke],
    rules: &[KeyRule],
    free_marking: bool,
    modern_tone: bool,
) -> Option<(u64, KeyRule)> {
    let cur_str = render_string(strokes, RenderMode::Vietnamese);

    for rule in rules {
        if rule.effect_type != EffectType::Tone {
            continue;
        }
        let tone = idx_to_tone(rule.effect);
        let target_id = if free_marking {
            if tone_valid_with_coda(strokes, tone) {
                find_tone_target(strokes, modern_tone)
            } else {
                None
            }
        } else {
            strokes
                .iter()
                .rev()
                .find(|s| s.rule.effect_type == EffectType::Appending)
                .filter(|s| is_viet_vowel(s.rule.effect_on))
                .map(|s| s.id)
        }?;

        let mut tmp = strokes.to_vec();
        tmp.push(KeyStroke {
            id: 0,
            rule: rule.clone(),
            target: Some(target_id),
            is_upper_case: false,
        });
        if cur_str == render_string(&tmp, RenderMode::Vietnamese) {
            continue;
        }
        let no_existing_tone = !strokes
            .iter()
            .any(|s| s.target == Some(target_id) && s.rule.effect_type == EffectType::Tone);
        if tone == Tone::None && no_existing_tone {
            if let Some(target_s) = strokes.iter().find(|s| s.id == target_id) {
                if char_tone(target_s.rule.result) == Tone::None {
                    return None;
                }
            }
        }
        return Some((target_id, rule.clone()));
    }

    for s in strokes.iter().rev() {
        for rule in rules {
            if rule.effect_type != EffectType::Mark {
                continue;
            }
            if s.rule.result == rule.effect_on && rule.effect > 0 {
                let tid = root_target_id(strokes, s);
                let mut tmp = strokes.to_vec();
                tmp.push(KeyStroke {
                    id: 0,
                    rule: rule.clone(),
                    target: Some(tid),
                    is_upper_case: false,
                });
                if cur_str == render_string(&tmp, RenderMode::Vietnamese) {
                    continue;
                }
                if is_syllable_valid(&tmp, false) {
                    return Some((tid, rule.clone()));
                }
            }
        }
    }

    None
}

fn has_uoh_tail(s: &str) -> bool {
    for pat in ["uơ", "ưo"] {
        if let Some(pos) = s.find(pat) {
            if s[pos + pat.len()..].chars().next().is_some_and(|c| c.is_alphabetic()) {
                return true;
            }
        }
    }
    false
}

#[derive(Debug, Clone)]
struct SyllableComposer {
    strokes: Vec<KeyStroke>,
    rule_set: RuleSet,
    free_marking: bool,
    modern_tone: bool,
    next_id: u64,
}

impl SyllableComposer {
    fn new(kind: MethodKind, free_marking: bool, modern_tone: bool) -> Self {
        Self {
            strokes: Vec::new(),
            rule_set: RuleSet::for_method(kind),
            free_marking,
            modern_tone,
            next_id: 1,
        }
    }

    fn sync_config(&mut self, config: &TypingConfig) {
        let kind = match config.input_method {
            InputMethod::Vni => MethodKind::Vni,
            InputMethod::Telex => {
                if config.simple_telex {
                    MethodKind::TelexSimple
                } else {
                    MethodKind::Telex
                }
            }
        };
        if self.rule_set.kind != kind {
            self.rule_set = RuleSet::for_method(kind);
        }
        self.free_marking = config.free_marking;
        self.modern_tone = config.modern_tone;
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn new_appending(&mut self, key: char, is_upper_case: bool) -> KeyStroke {
        KeyStroke {
            id: self.alloc_id(),
            is_upper_case,
            rule: KeyRule {
                key,
                effect_on: key,
                effect_type: EffectType::Appending,
                result: key,
                ..Default::default()
            },
            target: None,
        }
    }

    fn reset(&mut self) {
        self.strokes.clear();
    }

    fn is_empty(&self) -> bool {
        self.strokes.is_empty()
    }

    fn display_word(&self) -> String {
        let (_, last) = extract_last_word(&self.strokes, &self.rule_set.keys);
        render_string(&last, RenderMode::Vietnamese)
    }

    fn raw_word(&self) -> String {
        let (_, last) = extract_last_word(&self.strokes, &self.rule_set.keys);
        render_string(&last, RenderMode::English)
    }

    fn is_valid_complete(&self) -> bool {
        let (_, last) = extract_last_word(&self.strokes, &self.rule_set.keys);
        is_syllable_valid(&last, true)
    }

    fn restore_raw_last_word(&mut self) {
        let (mut prev, last) = extract_last_word(&self.strokes, &self.rule_set.keys);
        if last.is_empty() {
            return;
        }
        for s in last {
            if s.rule.key != '\0' {
                prev.push(self.new_appending(s.rule.key, s.is_upper_case));
            }
        }
        self.strokes = prev;
    }

    fn refresh_tone_target(&mut self, syllable: &mut Vec<KeyStroke>) {
        if !self.free_marking || !is_syllable_valid(syllable, false) {
            return;
        }
        let (_, vo, _) = split_cvc(syllable);
        if vo.is_empty() {
            return;
        }
        let Some(tone_idx) = syllable
            .iter()
            .enumerate()
            .rev()
            .find(|(_, s)| s.rule.effect_type == EffectType::Tone && s.target.is_some())
            .map(|(i, _)| i)
        else {
            return;
        };
        let new_target = find_tone_target(syllable, self.modern_tone);
        if syllable[tone_idx].target != new_target {
            syllable[tone_idx].target = new_target;
            let override_rule = KeyRule {
                key: '\0',
                ..syllable[tone_idx].rule.clone()
            };
            syllable.push(KeyStroke {
                id: self.alloc_id(),
                target: new_target,
                rule: KeyRule {
                    key: '\0',
                    effect_type: EffectType::Tone,
                    effect: 0,
                    ..Default::default()
                },
                is_upper_case: false,
            });
            syllable.push(KeyStroke {
                id: self.alloc_id(),
                target: new_target,
                rule: override_rule,
                is_upper_case: false,
            });
        }
    }

    fn push_key(&mut self, key: char, vietnamese_mode: bool) {
        let lower_key = to_lower_char(key);
        let is_upper = key.is_uppercase();
        if !vietnamese_mode || !self.rule_set.can_process_key(lower_key) {
            let s = self.new_appending(lower_key, is_upper);
            self.strokes.push(s);
            return;
        }

        let (mut prev, mut syllable) = extract_last_syllable(&self.strokes);
        let rules = self.rule_set.applicable_rules(lower_key);
        let mut generated = self.generate_for_syllable(&syllable, &rules, lower_key, is_upper);

        if generated.is_empty() {
            // Fallback: append key (and any virtual appended chars, e.g. w -> ư)
            let mut app = None;
            for r in &rules {
                if r.key == lower_key && r.effect_type == EffectType::Appending {
                    let upper = is_upper || r.effect_on.is_uppercase();
                    let mut rc = r.clone();
                    rc.effect_on = to_lower_char(rc.effect_on);
                    rc.result = rc.effect_on;
                    app = Some(KeyStroke {
                        id: self.alloc_id(),
                        rule: rc,
                        target: None,
                        is_upper_case: upper,
                    });
                    break;
                }
            }
            let first = app.unwrap_or_else(|| self.new_appending(lower_key, is_upper));
            let extra = first.rule.appended_rules.clone();
            generated.push(first);
            for mut er in extra {
                let upper = is_upper || er.effect_on.is_uppercase();
                er.key = '\0';
                er.effect_on = to_lower_char(er.effect_on);
                er.result = er.effect_on;
                generated.push(KeyStroke {
                    id: self.alloc_id(),
                    rule: er,
                    target: None,
                    is_upper_case: upper,
                });
            }

            // Shortcut uow -> ươ
            let mut check_comp = syllable.clone();
            check_comp.extend(generated.iter().cloned());
            let tl = render_string(&check_comp, RenderMode::TonelessLower);
            if !self.rule_set.super_keys.is_empty() && has_uoh_tail(&tl) {
                let sk = self.rule_set.super_keys[0];
                let s_rules = self.rule_set.applicable_rules(sk);
                if let Some((tid, mut missing_rule)) =
                    find_target_rule(&check_comp, &s_rules, self.free_marking, self.modern_tone)
                {
                    missing_rule.key = '\0';
                    generated.push(KeyStroke {
                        id: self.alloc_id(),
                        rule: missing_rule,
                        target: Some(tid),
                        is_upper_case: false,
                    });
                }
            }
        }

        syllable.extend(generated);
        self.refresh_tone_target(&mut syllable);
        prev.extend(syllable);
        self.strokes = prev;
    }

    fn generate_for_syllable(
        &mut self,
        syllable: &[KeyStroke],
        rules: &[KeyRule],
        lower_key: char,
        is_upper: bool,
    ) -> Vec<KeyStroke> {
        let mut out = Vec::new();
        if let Some(last) = syllable.last() {
            if last.rule.effect_type == EffectType::Appending
                && last.rule.key == lower_key
                && last.rule.key != last.rule.result
            {
                out.push(KeyStroke {
                    id: self.alloc_id(),
                    rule: KeyRule {
                        effect_type: EffectType::Mark,
                        effect: CharMark::Raw as u8,
                        key: '\0',
                        ..Default::default()
                    },
                    target: Some(last.id),
                    is_upper_case: false,
                });
                return out;
            }
        }

        if let Some((tid, rule)) =
            find_target_rule(syllable, rules, self.free_marking, self.modern_tone)
        {
            let eff_type = rule.effect_type;
            out.push(KeyStroke {
                id: self.alloc_id(),
                rule,
                target: Some(tid),
                is_upper_case: is_upper,
            });
            if eff_type != EffectType::Mark {
                return out;
            }
            let mut new_comp = syllable.to_vec();
            new_comp.extend(out.iter().cloned());
            if is_syllable_valid(&new_comp, true) {
                return out;
            }
            if let Some((vtid, mut vrule)) =
                find_target_rule(&new_comp, rules, self.free_marking, self.modern_tone)
            {
                vrule.key = '\0';
                out.push(KeyStroke {
                    id: self.alloc_id(),
                    rule: vrule,
                    target: Some(vtid),
                    is_upper_case: false,
                });
            }
            return out;
        }

        // Xử lý ươ/ưo + o -> uô
        let tl = render_string(syllable, RenderMode::TonelessLower);
        if tl.contains("ưo") || tl.contains("ươ") {
            let (_, vo, _) = split_cvc(syllable);
            let vowels: Vec<&KeyStroke> = vo
                .iter()
                .filter(|s| s.rule.effect_type == EffectType::Appending)
                .collect();
            if let Some(v0) = vowels.first() {
                let clear_mark = KeyStroke {
                    id: self.alloc_id(),
                    target: Some(v0.id),
                    rule: KeyRule {
                        effect_type: EffectType::Mark,
                        key: '\0',
                        effect: CharMark::None as u8,
                        ..Default::default()
                    },
                    is_upper_case: false,
                };
                let mut tmp = syllable.to_vec();
                tmp.push(clear_mark.clone());
                if let Some((tid, rule)) =
                    find_target_rule(&tmp, rules, self.free_marking, self.modern_tone)
                {
                    if tid != v0.id {
                        out.push(clear_mark);
                        out.push(KeyStroke {
                            id: self.alloc_id(),
                            rule,
                            target: Some(tid),
                            is_upper_case: is_upper,
                        });
                        return out;
                    }
                }
            }
        }

        // Hoàn tác dấu/thanh nếu không còn mục tiêu hợp lệ (vd: o + f + f -> of)
        let mut undo = Vec::new();
        let cur_tl = render_string(syllable, RenderMode::TonelessLower);
        for rule in rules {
            if rule.effect_type == EffectType::Tone {
                let tone = idx_to_tone(rule.effect);
                let tid = if self.free_marking {
                    if tone_valid_with_coda(syllable, tone) {
                        find_tone_target(syllable, self.modern_tone)
                    } else {
                        None
                    }
                } else {
                    syllable
                        .iter()
                        .rev()
                        .find(|s| s.rule.effect_type == EffectType::Appending)
                        .filter(|s| is_viet_vowel(s.rule.effect_on))
                        .map(|s| s.id)
                };
                if let Some(t) = tid {
                    undo.push(KeyStroke {
                        id: self.alloc_id(),
                        target: Some(t),
                        rule: KeyRule {
                            effect_type: EffectType::Tone,
                            effect: 0,
                            key: '\0',
                            ..Default::default()
                        },
                        is_upper_case: false,
                    });
                }
            } else if rule.effect_type == EffectType::Mark {
                for s in syllable.iter().rev() {
                    if s.rule.result == rule.effect_on {
                        let tid = root_target_id(syllable, s);
                        let cand = KeyStroke {
                            id: 0,
                            target: Some(tid),
                            rule: KeyRule {
                                key: '\0',
                                effect_type: EffectType::Mark,
                                effect: 0,
                                ..Default::default()
                            },
                            is_upper_case: false,
                        };
                        let mut tmp = syllable.to_vec();
                        tmp.push(cand.clone());
                        if cur_tl == render_string(&tmp, RenderMode::TonelessLower) {
                            continue;
                        }
                        let mut pushed = cand;
                        pushed.id = self.alloc_id();
                        undo.push(pushed);
                    }
                }
            }
        }
        if !undo.is_empty() {
            out.extend(undo);
            out.push(self.new_appending(lower_key, is_upper));
        }
        out
    }

    fn remove_last_char(&mut self) {
        let Some((last_id, last_key)) = self
            .strokes
            .iter()
            .rev()
            .find(|s| s.rule.effect_type == EffectType::Appending)
            .map(|s| (s.id, s.rule.key))
        else {
            return;
        };
        if !self.rule_set.can_process_key(last_key) {
            self.strokes.pop();
            return;
        }
        let (mut prev, last_comb) = extract_last_word(&self.strokes, &self.rule_set.keys);
        let mut new_comb: Vec<KeyStroke> = last_comb
            .into_iter()
            .filter(|s| s.id != last_id && s.target != Some(last_id))
            .collect();
        self.refresh_tone_target(&mut new_comb);
        prev.extend(new_comb);
        self.strokes = prev;
    }
}

/// Hàm dùng chung cho `telex::transform_telex` và `vni::transform_vni` (dùng khi sửa từ tại vị trí con trỏ)
pub(crate) fn transform_word_for_method(
    word: &str,
    ch: char,
    input_method: InputMethod,
    modern_tone: bool,
    free_marking: bool,
    simple_telex: bool,
) -> Option<String> {
    let kind = match input_method {
        InputMethod::Vni => MethodKind::Vni,
        InputMethod::Telex => {
            if simple_telex {
                MethodKind::TelexSimple
            } else {
                MethodKind::Telex
            }
        }
    };
    let mut composer = SyllableComposer::new(kind, free_marking, modern_tone);
    for c in word.chars() {
        composer.push_key(c, true);
    }
    let before = composer.display_word();
    composer.push_key(ch, true);
    let after = composer.display_word();

    let mut plain_append = before;
    plain_append.push(ch);
    if after != plain_append {
        Some(after)
    } else {
        None
    }
}

// --- Public Engine ---

pub struct Engine {
    pub current_word: String,
    pub raw_keys: String,
    pub has_transformed: bool,
    pub history: Vec<EngineStep>,
    pub last_word_before_space: Option<(String, String, bool)>,
    pub line_words: Vec<TypedWord>,
    pub spaces_after_word: usize,
    pub caret_offset: Option<usize>,
    pub at_start_of_line: bool,
    pub after_sentence_end: bool,
    pub saw_sentence_end_punct: bool,
    pub was_at_line_start: bool,
    pub was_at_sentence_start: bool,
    pub has_typed_in_line: bool,
    pub last_char_typed: Option<char>,
    pub has_space_before: bool,
    pub caret_needs_check: bool,
    composer: SyllableComposer,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            current_word: String::new(),
            raw_keys: String::new(),
            has_transformed: false,
            history: Vec::new(),
            last_word_before_space: None,
            line_words: Vec::new(),
            spaces_after_word: 0,
            caret_offset: None,
            at_start_of_line: true,
            after_sentence_end: false,
            saw_sentence_end_punct: false,
            was_at_line_start: false,
            was_at_sentence_start: false,
            has_typed_in_line: false,
            last_char_typed: None,
            has_space_before: false,
            caret_needs_check: false,
            composer: SyllableComposer::new(MethodKind::Telex, true, true),
        }
    }

    pub fn reset(&mut self) {
        self.current_word.clear();
        self.raw_keys.clear();
        self.has_transformed = false;
        self.history.clear();
        self.last_word_before_space = None;
        self.line_words.clear();
        self.caret_offset = None;
        self.has_space_before = false;
        self.caret_needs_check = false;
        self.spaces_after_word = 0;
        self.composer.reset();
    }

    pub fn on_enter(&mut self) {
        self.reset();
        self.at_start_of_line = true;
        self.has_typed_in_line = false;
        self.line_words.clear();
        self.last_char_typed = Some('\n');
    }

    pub fn on_arrow_left(&mut self) {
        if let Some(offset) = self.caret_offset {
            if offset > 0 {
                self.caret_offset = Some(offset - 1);
            }
        } else if !self.current_word.is_empty() {
            let count = self.current_word.chars().count();
            if count > 0 {
                self.caret_offset = Some(count - 1);
            }
        }
    }

    pub fn on_arrow_right(&mut self) {
        if let Some(offset) = self.caret_offset {
            let count = self.current_word.chars().count();
            if offset < count {
                self.caret_offset = Some(offset + 1);
            }
        }
    }

    pub fn on_mouse_click(&mut self) {
        self.reset();
        self.at_start_of_line = false;
        self.after_sentence_end = false;
        self.saw_sentence_end_punct = false;
        self.caret_needs_check = true;
    }

    pub fn on_window_change(&mut self) {
        self.reset();
        self.at_start_of_line = false;
        self.after_sentence_end = false;
        self.saw_sentence_end_punct = false;
        self.caret_needs_check = false;
    }

    pub fn should_auto_period_before_enter(&self) -> bool {
        if self.current_word.is_empty() {
            return false;
        }
        self.current_word
            .chars()
            .last()
            .is_some_and(|c| !matches!(c, '.' | '?' | '!' | ':' | ';' | ',' | '\n' | '\r'))
    }

    fn sync_fields_from_composer(&mut self) {
        self.current_word = self.composer.display_word();
        self.raw_keys = self.composer.raw_word();
        self.has_transformed =
            self.current_word != self.raw_keys || has_vietnamese_diacritic(&self.current_word);
    }

    pub fn handle_backspace(&mut self, _simple_telex: bool) {
        if !self.current_word.is_empty() {
            if self.composer.is_empty() {
                for c in self.current_word.chars() {
                    self.composer.push_key(c, true);
                }
            }
            self.composer.remove_last_char();
            self.sync_fields_from_composer();
            if !self.history.is_empty() {
                self.history.pop();
            }
            if self.current_word.is_empty() {
                self.has_transformed = false;
                self.raw_keys.clear();
                self.history.clear();
                self.composer.reset();
            }
        } else if let Some(last) = self.line_words.last_mut() {
            if last.spaces_after > 1 {
                last.spaces_after -= 1;
            } else {
                let prev = self.line_words.pop().unwrap();
                self.current_word = prev.word;
                self.raw_keys = prev.raw;
                self.has_transformed = prev.transformed;
                self.was_at_line_start = prev.was_line_start;
                self.was_at_sentence_start = prev.was_sentence_start;
                self.composer.reset();
                for c in self.raw_keys.chars() {
                    self.composer.push_key(c, self.has_transformed);
                }
            }
        } else if self.spaces_after_word > 0 {
            self.spaces_after_word -= 1;
            if self.spaces_after_word == 0 {
                if let Some((word, raw, trans)) = self.last_word_before_space.take() {
                    self.current_word = word;
                    self.raw_keys = raw;
                    self.has_transformed = trans;
                    self.composer.reset();
                    for c in self.raw_keys.chars() {
                        self.composer.push_key(c, self.has_transformed);
                    }
                }
            }
        }
    }

    pub fn process_char(&mut self, mut ch: char, config: &TypingConfig) -> KeyAction {
        if !config.enabled {
            self.current_word.push(ch);
            self.raw_keys.push(ch);
            self.last_char_typed = Some(ch);
            return KeyAction::PassThrough;
        }

        self.composer.sync_config(config);

        let is_telex2_bracket = !config.simple_telex
            && config.input_method == InputMethod::Telex
            && matches!(ch, '[' | ']' | '{' | '}');

        if !is_telex2_bracket && is_word_boundary(ch) {
            let was_space = ch == ' ';
            if was_space {
                self.spaces_after_word += 1;
                self.has_space_before = true;
            } else {
                self.has_space_before = false;
                self.spaces_after_word = 0;
            }

            if config.auto_restore
                && self.has_transformed
                && !self.composer.is_empty()
                && !self.composer.is_valid_complete()
            {
                let old_word = self.current_word.clone();
                self.composer.restore_raw_last_word();
                let restored = self.composer.display_word();
                let delta = compute_minimal_delta(&old_word, &restored);
                let restored_text = format!("{}{}", delta.text, ch);
                self.current_word.clear();
                self.raw_keys.clear();
                self.has_transformed = false;
                self.history.clear();
                self.caret_offset = None;
                self.last_char_typed = Some(ch);
                self.composer.reset();
                return KeyAction::Transform {
                    backspaces: delta.backspaces,
                    text: restored_text,
                };
            }

            if !self.current_word.is_empty() {
                self.line_words.push(TypedWord {
                    word: self.current_word.clone(),
                    raw: self.raw_keys.clone(),
                    transformed: self.has_transformed,
                    was_line_start: self.was_at_line_start,
                    was_sentence_start: self.was_at_sentence_start,
                    spaces_after: if was_space { 1 } else { 0 },
                });
                self.last_word_before_space = Some((
                    self.current_word.clone(),
                    self.raw_keys.clone(),
                    self.has_transformed,
                ));
            } else if was_space {
                if let Some(last) = self.line_words.last_mut() {
                    last.spaces_after += 1;
                }
            }

            if matches!(ch, '.' | '?' | '!') {
                self.saw_sentence_end_punct = true;
            } else if was_space && self.saw_sentence_end_punct {
                self.after_sentence_end = true;
                self.saw_sentence_end_punct = false;
            }

            self.current_word.clear();
            self.raw_keys.clear();
            self.has_transformed = false;
            self.history.clear();
            self.caret_offset = None;
            self.last_char_typed = Some(ch);
            self.composer.reset();
            return KeyAction::PassThrough;
        }

        let mut did_auto_caps = false;
        if self.current_word.is_empty() {
            let should_caps = (self.at_start_of_line && config.auto_caps_line)
                || (self.after_sentence_end && config.auto_caps_sentence);

            if should_caps && ch.is_ascii_lowercase() {
                ch = ch.to_ascii_uppercase();
                did_auto_caps = true;
            }

            self.was_at_line_start = self.at_start_of_line;
            self.was_at_sentence_start = self.after_sentence_end;
            self.at_start_of_line = false;
            self.after_sentence_end = false;
            self.saw_sentence_end_punct = false;
            self.has_typed_in_line = true;
        }

        self.last_char_typed = Some(ch);
        self.spaces_after_word = 0;
        self.has_space_before = false;

        if self.composer.is_empty() && !self.current_word.is_empty() {
            for c in self.current_word.chars() {
                self.composer.push_key(c, true);
            }
        }

        let old_word = self.current_word.clone();
        self.composer.push_key(ch, true);
        self.sync_fields_from_composer();

        let new_word = self.current_word.clone();
        self.history.push(EngineStep {
            display_word: new_word.clone(),
            raw_keys: self.raw_keys.clone(),
            has_transformed: self.has_transformed,
        });

        let delta = compute_minimal_delta(&old_word, &new_word);
        if !did_auto_caps && delta.backspaces == 0 && delta.text == ch.to_string() {
            KeyAction::PassThrough
        } else {
            KeyAction::Transform {
                backspaces: delta.backspaces,
                text: delta.text,
            }
        }
    }
}

/// Kiểm tra xem biến đổi có xảy ra hoàn toàn ở phía sau con trỏ (dùng cho dynamic caret UI Automation)
pub fn is_modification_behind_caret(post_word: &str, new_word: &str) -> bool {
    let post_len = post_word.chars().count();
    let new_chars: Vec<char> = new_word.chars().collect();
    let post_chars: Vec<char> = post_word.chars().collect();
    if new_chars.len() < post_len {
        return false;
    }
    new_chars[new_chars.len() - post_len..] == post_chars[..]
}

/// Kiểm tra ký tự ranh giới từ (chuẩn UniKey WordBreakSyms)
pub fn is_word_boundary(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '.' | ',' | ';' | ':' | '!' | '?' | '(' | ')' | '[' | ']' | '{' | '}'
            | '<' | '>' | '/' | '\\' | '|' | '@' | '#' | '$' | '%' | '^' | '&'
            | '*' | '-' | '_' | '+' | '=' | '~' | '`' | '"' | '\''
        )
}

/// Kiểm tra xem một chuỗi có chứa bất kỳ ký tự tiếng Việt có dấu nào không (non-ASCII > 127)
#[inline]
pub fn has_vietnamese_diacritic(word: &str) -> bool {
    word.chars().any(|c| (c as u32) > 127)
}

/// Kiểm tra âm tiết tiếng Việt hợp lệ (dùng cho automation / spellcheck)
pub fn is_valid_vietnamese_syllable(word: &str) -> bool {
    is_valid_vietnamese_phonotactics(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_word(engine: &mut Engine, s: &str, config: &TypingConfig) -> String {
        for c in s.chars() {
            engine.process_char(c, config);
        }
        engine.current_word.clone()
    }

    #[test]
    fn test_native_telex_core() {
        let config = TypingConfig::default();

        let mut e = Engine::new();
        assert_eq!(type_word(&mut e, "aw", &config), "ă");

        e.reset();
        assert_eq!(type_word(&mut e, "uwow", &config), "ươ");

        e.reset();
        assert_eq!(type_word(&mut e, "chuaarn", &config), "chuẩn");

        e.reset();
        assert_eq!(type_word(&mut e, "giamaf", &config), "giầm");

        e.reset();
        assert_eq!(type_word(&mut e, "ddafi", &config), "đài");

        e.reset();
        assert_eq!(type_word(&mut e, "VIEETJ", &config), "VIỆT");

        e.reset();
        assert_eq!(type_word(&mut e, "choas", &config), "choá");
    }

    #[test]
    fn test_native_telex_old_tone_style() {
        let mut config = TypingConfig::default();
        config.modern_tone = false;

        let mut e = Engine::new();
        assert_eq!(type_word(&mut e, "hoaf", &config), "hòa");
    }

    #[test]
    fn test_native_vni_core() {
        let mut config = TypingConfig::default();
        config.input_method = InputMethod::Vni;

        let mut e = Engine::new();
        assert_eq!(type_word(&mut e, "tie6ng1", &config), "tiếng");

        e.reset();
        assert_eq!(type_word(&mut e, "d9uo7ng2", &config), "đường");
    }

    #[test]
    fn test_native_backspace_and_auto_restore() {
        let config = TypingConfig::default();
        let mut e = Engine::new();
        assert_eq!(type_word(&mut e, "loanj", &config), "loạn");
        e.handle_backspace(false);
        assert_eq!(e.current_word, "lọa");

        e.reset();
        type_word(&mut e, "tesst", &config);
        let action = e.process_char(' ', &config);
        match action {
            KeyAction::Transform { text, .. } => assert!(text.ends_with(' ')),
            other => panic!("expected auto-restore transform, got {other:?}"),
        }
    }
}
