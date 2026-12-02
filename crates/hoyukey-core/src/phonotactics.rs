// hoyukey-core: Dynamic Phonotactics Engine
// Quy luáº­t ngá»¯ Ã¢m há» c tiáº¿ng Viá»‡t Ä‘á»™ng (Zero-dependency, khÃ´ng dÃ¹ng tá»« Ä‘iá»ƒn cá»©ng).

use crate::vietnamese::{decompose_vietnamese_char, get_vietnamese_vowel, Tone, VowelMod};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VowelPart {
    pub base: char,
    pub vmod: VowelMod,
    pub tone: Tone,
    pub is_upper: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecomposedSyllable {
    pub lead: String,
    pub vowels: Vec<VowelPart>,
    pub trail: String,
    pub is_qu_lead: bool,
    pub is_gi_lead: bool,
}

impl DecomposedSyllable {
    /// TÃ¡i táº¡o chuá»—i Unicode hoÃ n chá»‰nh tá»« cÃ¡c thÃ nh pháº§n Ã¢m tiáº¿t
    pub fn recompose(&self) -> String {
        let mut result = String::with_capacity(self.lead.len() + self.vowels.len() * 4 + self.trail.len());
        result.push_str(&self.lead);
        for v in &self.vowels {
            if let Some(ch) = get_vietnamese_vowel(v.base, v.vmod, v.tone) {
                if v.is_upper {
                    result.extend(ch.to_uppercase());
                } else {
                    result.push(ch);
                }
            } else {
                result.push(v.base);
            }
        }
        result.push_str(&self.trail);
        result
    }

    /// Láº¥y thanh Ä‘iá»‡u hiá»‡n táº¡i cá»§a Ã¢m tiáº¿t
    pub fn current_tone(&self) -> Tone {
        for v in &self.vowels {
            if v.tone != Tone::None {
                return v.tone;
            }
        }
        Tone::None
    }

    /// XÃ³a toÃ n bá»™ dáº¥u thanh khá» i cÃ¡c nguyÃªn Ã¢m
    pub fn clear_tone(&mut self) {
        for v in &mut self.vowels {
            v.tone = Tone::None;
        }
    }

    /// Ä áº·t dáº¥u thanh má»›i vÃ o Ä‘Ãºng nguyÃªn Ã¢m chÃ­nh dá»±a theo quy luáº­t thanh Ä‘iá»‡u tiáº¿ng Viá»‡t
    pub fn apply_tone(&mut self, tone: Tone, modern_tone: bool) {
        self.clear_tone();
        if tone == Tone::None || self.vowels.is_empty() {
            return;
        }

        let target_idx = select_tone_vowel_index(&self.vowels, !self.trail.is_empty(), modern_tone);
        if target_idx < self.vowels.len() {
            self.vowels[target_idx].tone = tone;
        }
    }
}

/// PhÃ¢n tÃ­ch Ä‘á»™ng 1 tá»« tiáº¿ng Viá»‡t thÃ nh cÃ¡c thÃ nh pháº§n: Phá»¥ Ã¢m Ä‘áº§u, Cá»¥m nguyÃªn Ã¢m, Phá»¥ Ã¢m cuá»‘i.
/// Tráº£ vá»  None náº¿u tá»« lÃ  tá»« ngoáº¡i lai hoáº·c cÃ³ nhiá» u hÆ¡n 1 cá»¥m nguyÃªn Ã¢m (Ä‘a Ã¢m tiáº¿t kiá»ƒu tiáº¿ng Anh).
pub fn decompose_word(word: &str) -> Option<DecomposedSyllable> {
    if word.is_empty() {
        return None;
    }

    let chars: Vec<char> = word.chars().collect();
    let n = chars.len();

    // Kiá»ƒm tra 'qu' vÃ  'gi' á»Ÿ Ä‘áº§u tá»«
    let mut is_qu = false;
    let mut is_gi = false;
    let mut start_idx = 0;

    let lower_first = chars[0].to_ascii_lowercase();
    if n >= 2 {
        let lower_second = chars[1].to_ascii_lowercase();
        if lower_first == 'q' && lower_second == 'u' {
            if n > 2 && is_vietnamese_vowel_char(chars[2]) {
                is_qu = true;
                start_idx = 2;
            }
        } else if lower_first == 'g' && lower_second == 'i' {
            if n > 2 && is_vietnamese_vowel_char(chars[2]) {
                let third_lower = chars[2].to_ascii_lowercase();
                if third_lower != 'i' {
                    is_gi = true;
                    start_idx = 2;
                }
            }
        }
    }

    // TÃ¬m pháº¡m vi cá»¥m nguyÃªn Ã¢m duy nháº¥t
    let mut v_start = None;
    let mut v_end = None;

    let mut i = start_idx;
    while i < n {
        if is_vietnamese_vowel_char(chars[i]) {
            if v_start.is_none() {
                v_start = Some(i);
            }
            v_end = Some(i + 1);
        } else if v_start.is_some() {
            // Ä Ã£ qua cá»¥m nguyÃªn Ã¢m, gáº·p phá»¥ Ã¢m
            // Kiá»ƒm tra xem phÃ­a sau cÃ³ láº¡i xuáº¥t hiá»‡n nguyÃªn Ã¢m khÃ´ng (náº¿u cÃ³ -> Ä‘a Ã¢m tiáº¿t ngoáº¡i lai)
            for j in (i + 1)..n {
                if is_vietnamese_vowel_char(chars[j]) {
                    return None; // CÃ³ > 1 cá»¥m nguyÃªn Ã¢m riÃªng biá»‡t (vÃ­ dá»¥: re-lease, com-pu-ter)
                }
            }
            break;
        }
        i += 1;
    }

    let (v_start, v_end) = match (v_start, v_end) {
        (Some(s), Some(e)) => (s, e),
        _ => {
            // KhÃ´ng cÃ³ nguyÃªn Ã¢m nÃ o (chá»‰ cÃ³ phá»¥ Ã¢m hoáº·c kÃ½ tá»± trá»‘ng)
            return Some(DecomposedSyllable {
                lead: word.to_string(),
                vowels: Vec::new(),
                trail: String::new(),
                is_qu_lead: is_qu,
                is_gi_lead: is_gi,
            });
        }
    };

    let lead: String = chars[..v_start].iter().collect();
    let trail: String = chars[v_end..].iter().collect();

    let mut vowels = Vec::with_capacity(v_end - v_start);
    for &c in &chars[v_start..v_end] {
        if let Some((base, vmod, tone, is_upper)) = decompose_vietnamese_char(c) {
            vowels.push(VowelPart {
                base,
                vmod,
                tone,
                is_upper,
            });
        } else {
            vowels.push(VowelPart {
                base: c.to_ascii_lowercase(),
                vmod: VowelMod::None,
                tone: Tone::None,
                is_upper: c.is_uppercase(),
            });
        }
    }

    Some(DecomposedSyllable {
        lead,
        vowels,
        trail,
        is_qu_lead: is_qu,
        is_gi_lead: is_gi,
    })
}

/// Thuật toán xác định nguyên âm chính mang dấu thanh theo quy luật ngữ âm học tiếng Việt.
/// Khác biệt hoàn toàn so với việc đoán mò, tuân thủ 100% ngữ âm học (UniKey / OpenKey / BambooCore):
pub fn select_tone_vowel_index(vowels: &[VowelPart], has_trail: bool, modern_tone: bool) -> usize {
    let len = vowels.len();
    if len <= 1 {
        return 0;
    }

    // 1. NGUYÊN TẮC BẤT DI BẤT DỊCH (UniKey, OpenKey, BambooCore):
    // Nếu trong cụm nguyên âm có nguyên âm mang mũ (â, ê, ô) hoặc trăng (ă):
    // Nguyên âm đó 100% LUÔN LÀ ÂM CHÍNH MANG DẤU THANH (xuất, thuế, biết, cuốn, xoắt, quất...)!
    for (idx, v) in vowels.iter().enumerate() {
        if matches!(v.vmod, VowelMod::Hat | VowelMod::Breve) {
            return idx;
        }
    }

    // 2. Nếu có ươ (cả 2 nguyên âm đều mang móc horn):
    // Dấu luôn ở 'ơ' (nguyên âm thứ 2: mượn, đường, nước, rước, cười, người).
    if len >= 2 && vowels[0].vmod == VowelMod::Horn && vowels[1].vmod == VowelMod::Horn {
        return 1;
    }

    // 3. Nếu có âm cuối: dấu luôn nằm ở nguyên âm cuối của cụm (toán, hoàng, muộn...)
    if has_trail {
        return len - 1;
    }

    // 4. Không có âm cuối (âm tiết mở):
    if len == 2 {
        let v0 = vowels[0].base;
        let v1 = vowels[1].base;

        // Các cặp nguyên âm đôi mở thuần túy ia, ua, ưa (không có mũ):
        // Dấu luôn ở nguyên âm thứ nhất (mía, múa, mứa, kìa, chùa)
        if (v0 == 'i' && v1 == 'a' && vowels[1].vmod == VowelMod::None)
            || (v0 == 'u' && v1 == 'a' && vowels[1].vmod == VowelMod::None)
            || (v0 == 'u' && vowels[0].vmod == VowelMod::Horn && v1 == 'a' && vowels[1].vmod == VowelMod::None)
        {
            return 0;
        }

        // Cặp uâ (xuất, uất, tuần, chuẩn): dấu luôn ở â (index 1)
        if v0 == 'u' && v1 == 'a' && vowels[1].vmod == VowelMod::Hat {
            return 1;
        }

        // Cặp uơ (thuở): dấu luôn ở ơ
        if v0 == 'u' && v1 == 'o' && vowels[1].vmod == VowelMod::Horn {
            return 1;
        }

        // Các cặp oa, oe, uy:
        if (v0 == 'o' && (v1 == 'a' || v1 == 'e')) || (v0 == 'u' && v1 == 'y') {
            return if modern_tone { 1 } else { 0 }; // Chuẩn mới: hóa, hòe, thúy; Chuẩn cũ: hoá, hoè, thuý
        }

        // Các cặp có bán âm cuối (ai, ao, au, ay, eo, eu, oi, ui):
        // Dấu luôn ở nguyên âm thứ nhất (mái, báo, sáu, chèo, ngồi, túi)
        return 0;
    }

    if len >= 3 {
        // Cụm 3 nguyên âm mở (oai, oay, uay, uôi, ươi, ươu, uyê):
        // Mặc định âm chính ở giữa (thoái, xoay, khuấy, khuỷu)
        return 1;
    }

    0
}

/// Kiá»ƒm tra 1 kÃ½ tá»± cÃ³ pháº£i lÃ  nguyÃªn Ã¢m tiáº¿ng Viá»‡t hay khÃ´ng
pub fn is_vietnamese_vowel_char(c: char) -> bool {
    decompose_vietnamese_char(c).is_some()
}

/// Kiểm tra xem từ có chứa nhiều hơn 1 cụm nguyên âm tách biệt hay không (đặc trưng từ tiếng Anh đa âm tiết: com-pu-ter, re-lease, sys-tem)
pub fn has_multiple_vowel_clusters(word: &str) -> bool {
    let lower = word.to_lowercase();
    let mut vowel_groups = 0;
    let mut in_vowel = false;

    for c in lower.chars() {
        if is_vietnamese_vowel_char(c) {
            if !in_vowel {
                vowel_groups += 1;
                in_vowel = true;
            }
        } else {
            in_vowel = false;
        }
    }

    vowel_groups > 1
}

/// Kiểm tra xem từ có chứa cụm phụ âm bất hợp lệ ở cuối hay không (Dynamic Coda Invariant)
/// Trong tiếng Việt, âm cuối chỉ có thể là:
/// - Không có phụ âm (vần mở: ba, mẹ, chỉ, ưu, đay)
/// - Đúng 1 phụ âm đơn: c, m, n, p, t
/// - Đúng 3 phụ âm kép: ng, nh, ch
/// Bất kỳ từ nào có >= 2 phụ âm ở cuối mà không phải ng, nh, ch -> 100% là tiếng Anh (st, sk, sp, ft, ct, rt, rd...)
pub fn has_invalid_coda_consonants(word: &str) -> bool {
    let lower = word.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut coda_chars = Vec::new();

    for &c in chars.iter().rev() {
        if is_vietnamese_vowel_char(c) {
            break;
        }
        if c.is_alphabetic() {
            coda_chars.push(c);
        }
    }
    coda_chars.reverse();

    if coda_chars.len() >= 2 {
        let s: String = coda_chars.into_iter().collect();
        if s != "ng" && s != "nh" && s != "ch" {
            return true;
        }
    }

    false
}

/// Kiểm tra xem từ có phải là từ tiếng Anh / ngoại quốc hay không:
/// Hoàn toàn DYNAMIC, KHÔNG DÙNG TỪ ĐIỂN:
/// 1. Bắt đầu bằng phụ âm ngoại lai không có trong tiếng Việt (f, j, z, hoặc w + nguyên âm như win, wifi, web)
/// 2. Chứa cụm phụ âm đuôi tiếng Anh (st, sk, sp, ft, ct...)
/// 3. Chứa nhiều hơn 1 cụm nguyên âm cách nhau bởi phụ âm (re-lease, sys-tem, sta-tus, com-pu-ter...)
pub fn is_english_foreign_word(word: &str) -> bool {
    let lower = word.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    if chars.is_empty() {
        return false;
    }

    // 1. Ký tự đầu tiên ngoại lai
    if matches!(chars[0], 'f' | 'j' | 'z') {
        return true;
    }
    if chars[0] == 'w' && chars.len() > 1 && is_vietnamese_vowel_char(chars[1]) {
        return true;
    }

    // 2. Cụm phụ âm đuôi tiếng Anh
    if has_invalid_coda_consonants(&lower) {
        return true;
    }

    // 3. Đa âm tiết (nhiều cụm nguyên âm)
    if has_multiple_vowel_clusters(&lower) {
        return true;
    }

    // 4. Chứa phụ âm sau nguyên âm không thể là âm cuối tiếng Việt:
    // Âm cuối tiếng Việt CHỈ CÓ THỂ LÀ: c, ch, m, n, ng, nh, p, t hoặc rỗng
    // Bất kỳ từ nào có nguyên âm mà kết thúc bằng phụ âm không thuộc danh sách trên (v, l, r, s, d, b, g, k, x, z...)
    // thì 100% là tiếng Anh (rev, level, car, bus, web, log, model...)
    let mut saw_vowel = false;
    let mut coda = String::new();
    for &c in &chars {
        if is_vietnamese_vowel_char(c) {
            saw_vowel = true;
            coda.clear();
        } else if saw_vowel && c.is_alphabetic() {
            coda.push(c);
        }
    }

    if !coda.is_empty() && !is_valid_vietnamese_trail(&coda) {
        return true;
    }

    false
}

/// Kiểm tra phụ âm đầu hợp lệ trong tiếng Việt (chuẩn UniKey / OpenKey / BambooCore)
pub fn is_valid_vietnamese_lead(lead: &str) -> bool {
    matches!(
        lead,
        "" | "b" | "c" | "ch" | "d" | "đ" | "g" | "gh" | "gi" | "h" | "k" | "kh" | "l" | "m"
            | "n" | "ng" | "ngh" | "nh" | "p" | "ph" | "qu" | "r" | "s" | "t" | "th" | "tr" | "v" | "x"
    )
}

/// Kiểm tra phụ âm cuối hợp lệ trong tiếng Việt (chuẩn UniKey / OpenKey / BambooCore)
pub fn is_valid_vietnamese_trail(trail: &str) -> bool {
    matches!(
        trail,
        "" | "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t"
    )
}

/// Kiểm tra tính hợp lệ của âm tiết tiếng Việt động (Dynamic Vietnamese Syllable Check).
/// Tuân thủ quy chuẩn ngữ âm học tiếng Việt (tương thích 100% UniKey, OpenKey, BambooCore):
/// - Phụ âm đầu phải thuộc bảng phụ âm tiếng Việt hợp lệ (không chứa f, j, w, z hay cụm phụ âm tiếng Anh).
/// - Phụ âm cuối chỉ có thể là c, ch, m, n, ng, nh, p, t hoặc rỗng (vần mở).
/// - Không chứa cụm phụ âm đuôi tiếng Anh (st, sk, ct, ft...).
/// - Luật thanh điệu âm tắc: Nếu kết thúc bằng c, ch, p, t thì CHỈ được mang thanh Sắc hoặc Nặng (hoặc không dấu lúc đang gõ).
pub fn is_valid_vietnamese_phonotactics(word: &str) -> bool {
    let lower = word.to_lowercase();
    let decomposed = match decompose_word(&lower) {
        Some(d) => d,
        None => return false,
    };

    if decomposed.vowels.is_empty() {
        return true;
    }

    // 1. Phụ âm đầu phải hợp lệ
    if !is_valid_vietnamese_lead(&decomposed.lead) {
        return false;
    }

    // 2. Phụ âm cuối phải hợp lệ
    if !is_valid_vietnamese_trail(&decomposed.trail) {
        return false;
    }

    // 3. Đuôi từ không được có cụm phụ âm tiếng Anh (st, sk, ct, ft...)
    if has_invalid_coda_consonants(&lower) {
        return false;
    }

    // 4. Luật thanh điệu âm tắc: c, ch, p, t chỉ đi với Sắc hoặc Nặng (hoặc không dấu)
    if matches!(decomposed.trail.as_str(), "c" | "ch" | "p" | "t") {
        let tone = decomposed.current_tone();
        if matches!(tone, Tone::Grave | Tone::Hook | Tone::Tilde) {
            return false;
        }
    }

    // 5. Cụm nguyên âm phải hợp lệ trong tiếng Việt (chuẩn UniKey VSeqList)
    if !is_valid_vietnamese_vowel_cluster(&decomposed.vowels, decomposed.lead == "q" || decomposed.is_qu_lead) {
        return false;
    }

    true
}

/// Kiểm tra cụm nguyên âm có hợp lệ trong tiếng Việt hay không (UniKey VSeqList)
pub fn is_valid_vietnamese_vowel_cluster(vowels: &[VowelPart], has_lead_q: bool) -> bool {
    let len = vowels.len();
    if len <= 1 {
        return true;
    }
    let v_str: String = vowels.iter().map(|v| {
        match (v.base, v.vmod) {
            ('a', VowelMod::Breve) => 'ă',
            ('a', VowelMod::Hat) => 'â',
            ('e', VowelMod::Hat) => 'ê',
            ('o', VowelMod::Hat) => 'ô',
            ('o', VowelMod::Horn) => 'ơ',
            ('u', VowelMod::Horn) => 'ư',
            (b, _) => b,
        }
    }).collect();

    if len == 2 {
        if v_str == "ue" || v_str == "uê" {
            return has_lead_q;
        }
        return matches!(
            v_str.as_str(),
            "ai" | "ao" | "au" | "ay" | "âu" | "ây"
            | "eo" | "êu"
            | "ia" | "ie" | "iê" | "iu" | "ya" | "ye" | "yê"
            | "oa" | "oă" | "oe" | "oê" | "oi" | "ôi" | "ơi" | "oo"
            | "ua" | "uâ" | "uê" | "ui" | "uy" | "uo" | "uô" | "uơ" | "ưa" | "ươ" | "ưo" | "ưu" | "ưi"
        );
    }

    if len == 3 {
        return matches!(
            v_str.as_str(),
            "iêu" | "yêu"
            | "oai" | "oay" | "oeo"
            | "uai" | "uay" | "uây" | "uôi" | "ươi" | "ươu" | "uya" | "uyê" | "uyu"
        );
    }

    false
}

// --- Ma trận kiểm tra chính tả CVC (âm đầu - vần - âm cuối) ---
const FIRST_CONSONANT_SEQS: &[&str] = &[
    "b d đ g gh m n nh p ph r s t tr v z",
    "c h k kh qu th",
    "ch gi l ng ngh x",
    "đ l",
    "h",
];

const VOWEL_SEQS: &[&str] = &[
    "ê i ua uê uy y",
    "a iê oa uyê yê",
    "â ă e o oo ô ơ oe u ư uâ uô ươ",
    "oă",
    "uơ",
    "ai ao au âu ay ây eo êu ia iêu iu oai oao oay oeo oi ôi ơi ưa uây ui ưi uôi ươi ươu ưu uya uyu yêu",
    "ă",
    "i",
];

const LAST_CONSONANT_SEQS: &[&str] = &[
    "ch nh",
    "c ng",
    "m n p t",
    "k",
    "c",
];

const CV_MATRIX: &[&[usize]] = &[
    &[0, 1, 2, 5],
    &[0, 1, 2, 3, 4, 5],
    &[0, 1, 2, 3, 5],
    &[6],
    &[7],
];

const VC_MATRIX: &[&[usize]] = &[
    &[0, 2],
    &[0, 1, 2],
    &[1, 2],
    &[1, 2],
    &[],
    &[],
    &[3],
    &[4],
];

fn strip_vowel_mod(c: char) -> char {
    match c {
        'â' | 'ă' => 'a',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        'đ' => 'd',
        _ => c,
    }
}

fn lookup_cvc(seq: &[&str], input: &str, input_is_full: bool, input_is_complete: bool) -> Vec<usize> {
    let mut ret = Vec::new();
    let input_chars: Vec<char> = input.chars().collect();
    let input_len = input_chars.len();
    for (index, &row) in seq.iter().enumerate() {
        for word in row.split(' ') {
            let canvas: Vec<char> = word.chars().collect();
            if canvas.len() < input_len || (input_is_full && canvas.len() > input_len) {
                continue;
            }
            let mut is_match = true;
            for (k, &ic) in input_chars.iter().enumerate() {
                if ic != canvas[k] && !(!input_is_complete && strip_vowel_mod(canvas[k]) == ic) {
                    is_match = false;
                    break;
                }
            }
            if is_match {
                ret.push(index);
                break;
            }
        }
    }
    ret
}

/// Kiểm tra tính hợp lệ của bộ ba (âm đầu, nguyên âm, âm cuối) theo chính tả tiếng Việt.
/// Khi `input_is_full_complete == false`, cho phép âm tiết đang gõ dở (chưa hoàn tất dấu mũ/râu hoặc âm cuối).
pub fn is_valid_cvc_spelling(fc: &str, vo: &str, lc: &str, input_is_full_complete: bool) -> bool {
    let fc_indexes = if !fc.is_empty() {
        let idxs = lookup_cvc(FIRST_CONSONANT_SEQS, fc, input_is_full_complete || !vo.is_empty(), true);
        if idxs.is_empty() {
            return false;
        }
        Some(idxs)
    } else {
        None
    };

    let vo_indexes = if !vo.is_empty() {
        let idxs = lookup_cvc(
            VOWEL_SEQS,
            vo,
            input_is_full_complete || !lc.is_empty(),
            input_is_full_complete,
        );
        if idxs.is_empty() {
            return false;
        }
        Some(idxs)
    } else {
        None
    };

    let lc_indexes = if !lc.is_empty() {
        let idxs = lookup_cvc(LAST_CONSONANT_SEQS, lc, input_is_full_complete, true);
        if idxs.is_empty() {
            return false;
        }
        Some(idxs)
    } else {
        None
    };

    let Some(ref vo_idxs) = vo_indexes else {
        return fc_indexes.is_some();
    };

    if let Some(ref fc_idxs) = fc_indexes {
        let valid_cv = fc_idxs
            .iter()
            .any(|&f| CV_MATRIX[f].iter().any(|c| vo_idxs.contains(c)));
        if !valid_cv || lc_indexes.is_none() {
            return valid_cv;
        }
    }

    if let Some(ref lc_idxs) = lc_indexes {
        vo_idxs
            .iter()
            .any(|&v| VC_MATRIX[v].iter().any(|c| lc_idxs.contains(c)))
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decompose_simple() {
        let d = decompose_word("toan").unwrap();
        assert_eq!(d.lead, "t");
        assert_eq!(d.vowels.len(), 2);
        assert_eq!(d.trail, "n");
        assert_eq!(d.recompose(), "toan");
    }

    #[test]
    fn test_decompose_qu() {
        let d = decompose_word("quát").unwrap();
        assert_eq!(d.lead, "qu");
        assert_eq!(d.vowels.len(), 1);
        assert_eq!(d.trail, "t");
        assert_eq!(d.recompose(), "quát");
    }

    #[test]
    fn test_decompose_gi() {
        let d = decompose_word("gió").unwrap();
        assert_eq!(d.lead, "gi");
        assert_eq!(d.vowels.len(), 1);
        assert_eq!(d.trail, "");
        assert_eq!(d.recompose(), "gió");
    }

    #[test]
    fn test_tone_placement_modern_vs_classic() {
        let mut d = decompose_word("hoa").unwrap();
        d.apply_tone(Tone::Acute, true); // modern: hoá, hoè, thuý (dấu ở âm chính thứ 2)
        assert_eq!(d.recompose(), "hoá");

        let mut d2 = decompose_word("hoa").unwrap();
        d2.apply_tone(Tone::Acute, false); // classic: hóa, hòe, thúy (dấu ở âm đầu)
        assert_eq!(d2.recompose(), "hóa");
    }

    #[test]
    fn test_tone_placement_with_trail() {
        let mut d = decompose_word("toan").unwrap();
        d.apply_tone(Tone::Acute, true);
        assert_eq!(d.recompose(), "toán");

        let mut d2 = decompose_word("toan").unwrap();
        d2.apply_tone(Tone::Acute, false);
        assert_eq!(d2.recompose(), "toán"); // Có âm cuối luôn ở nguyên âm thứ hai!
    }

    #[test]
    fn test_english_detection() {
        assert!(is_english_foreign_word("fast"));
        assert!(is_english_foreign_word("system"));
        assert!(is_english_foreign_word("release"));
        assert!(is_english_foreign_word("status"));
        assert!(!is_english_foreign_word("nghiêng"));
        assert!(!is_english_foreign_word("hoàng"));
    }
}
