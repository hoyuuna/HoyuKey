// hoyukey-core: Vietnamese charset & text converter (Toolkit)

use crate::config::Charset;
use crate::syllable_table::{tcvn3_table, unicode_table, vni_win_table};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseMode {
    Keep,
    Upper,
    Lower,
    Title,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvertOptions {
    pub src_charset: Charset,
    pub dst_charset: Charset,
    pub case_mode: CaseMode,
    pub strip_diacritics: bool,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            src_charset: Charset::Unicode,
            dst_charset: Charset::Unicode,
            case_mode: CaseMode::Keep,
            strip_diacritics: false,
        }
    }
}

pub fn convert_text(input: &str, opts: ConvertOptions) -> String {
    if input.is_empty() {
        return String::new();
    }

    // 1. Decode source charset -> Unicode
    let mut text = match opts.src_charset {
        Charset::Unicode => input.to_string(),
        Charset::Tcvn3 => decode_tcvn3(input),
        Charset::VniWindows => decode_vni_win(input),
    };

    // 2. Strip diacritics (if enabled)
    if opts.strip_diacritics {
        text = strip_vietnamese_diacritics(&text);
    }

    // 3. Apply case transform
    text = match opts.case_mode {
        CaseMode::Keep => text,
        CaseMode::Upper => text.to_uppercase(),
        CaseMode::Lower => text.to_lowercase(),
        CaseMode::Title => to_title_case(&text),
    };

    // 4. Encode Unicode -> destination charset
    match opts.dst_charset {
        Charset::Unicode => text,
        Charset::Tcvn3 => encode_tcvn3(&text),
        Charset::VniWindows => encode_vni_win(&text),
    }
}

fn decode_tcvn3(input: &str) -> String {
    let tcvn = tcvn3_table();
    let uni = unicode_table();
    let mut out = String::with_capacity(input.len());

    for ch in input.chars() {
        let code = ch as u32;
        if code >= 0xA1 && code <= 0xFE {
            let b = code as u8;
            // TCVN3 shares non-base accented codes between upper/lower; prefer lowercase (odd index)
            // except distinct uppercase base vowels (A2=Â, A1=Ă, A3=Ê, A4=Ô, A5=Ơ, A6=Ư, A7=Đ).
            let mut found = None;
            for (idx, &tb) in tcvn.iter().enumerate() {
                if tb == b {
                    found = Some(uni[idx]);
                    if idx % 2 == 1 {
                        break;
                    }
                }
            }
            if let Some(u) = found {
                out.push(u);
                continue;
            }
        }
        out.push(ch);
    }
    out
}

fn decode_vni_win(input: &str) -> String {
    let vni = vni_win_table();
    let uni = unicode_table();
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        let c1 = chars[i] as u32;
        if c1 <= 0xFF {
            // Try 2-char VNI sequence first (base + combining tone/hat byte)
            if i + 1 < chars.len() {
                let c2 = chars[i + 1] as u32;
                if c2 >= 0x80 && c2 <= 0xFF {
                    let pair = (c1 as u16) | ((c2 as u16) << 8);
                    if let Some(idx) = vni.iter().position(|&v| v == pair) {
                        out.push(uni[idx]);
                        i += 2;
                        continue;
                    }
                }
            }
            // Try 1-char VNI code (e.g. 0xD1=Đ, 0xF1=đ, 0xD4=Ơ, 0xF4=ơ, 0xD6=Ư, 0xF6=ư, i/í/ì/ỉ/ĩ/ị, ỵ)
            if c1 >= 0x80 {
                let single = c1 as u16;
                if let Some(idx) = vni.iter().position(|&v| v == single) {
                    out.push(uni[idx]);
                    i += 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn encode_tcvn3(input: &str) -> String {
    let tcvn = tcvn3_table();
    let uni = unicode_table();
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if (ch as u32) > 127 {
            if let Some(idx) = uni.iter().position(|&u| u == ch) {
                out.push(tcvn[idx] as char);
                continue;
            }
        }
        out.push(ch);
    }
    out
}

fn encode_vni_win(input: &str) -> String {
    let vni = vni_win_table();
    let uni = unicode_table();
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if (ch as u32) > 127 {
            if let Some(idx) = uni.iter().position(|&u| u == ch) {
                let val = vni[idx];
                out.push((val & 0xFF) as u8 as char);
                let hi = (val >> 8) as u8;
                if hi != 0 {
                    out.push(hi as char);
                }
                continue;
            }
        }
        out.push(ch);
    }
    out
}

pub fn strip_vietnamese_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ấ' | 'Ầ'
            | 'Ẩ' | 'Ẫ' | 'Ậ' => 'A',
            'đ' => 'd',
            'Đ' => 'D',
            'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => 'e',
            'É' | 'È' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' => 'E',
            'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'Í' | 'Ì' | 'Ỉ' | 'Ĩ' | 'Ị' => 'I',
            'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'Ó' | 'Ò' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ớ' | 'Ờ'
            | 'Ở' | 'Ỡ' | 'Ợ' => 'O',
            'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => 'u',
            'Ú' | 'Ù' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' => 'U',
            'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'Ý' | 'Ỳ' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'Y',
            other => other,
        };
        out.push(mapped);
    }
    out
}

fn to_title_case(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut new_word = true;
    for ch in input.chars() {
        if ch.is_alphabetic() {
            if new_word {
                for up in ch.to_uppercase() {
                    out.push(up);
                }
                new_word = false;
            } else {
                for lo in ch.to_lowercase() {
                    out.push(lo);
                }
            }
        } else {
            out.push(ch);
            new_word = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_vni_windows() {
        let sample = "Tiếng Việt Có Dấu: Ă Â Đ Ê Ô Ơ Ư ă â đ ê ô ơ ư ỵ Ỹ";
        let to_vni = convert_text(
            sample,
            ConvertOptions {
                src_charset: Charset::Unicode,
                dst_charset: Charset::VniWindows,
                case_mode: CaseMode::Keep,
                strip_diacritics: false,
            },
        );
        assert_ne!(to_vni, sample);
        let back = convert_text(
            &to_vni,
            ConvertOptions {
                src_charset: Charset::VniWindows,
                dst_charset: Charset::Unicode,
                case_mode: CaseMode::Keep,
                strip_diacritics: false,
            },
        );
        assert_eq!(back, sample);
    }

    #[test]
    fn test_roundtrip_tcvn3_lowercase_and_bases() {
        let sample = "tiếng việt có dấu: Ă Â Đ Ê Ô Ơ Ư ă â đ ê ô ơ ư";
        let to_tcvn = convert_text(
            sample,
            ConvertOptions {
                src_charset: Charset::Unicode,
                dst_charset: Charset::Tcvn3,
                case_mode: CaseMode::Keep,
                strip_diacritics: false,
            },
        );
        assert_ne!(to_tcvn, sample);
        let back = convert_text(
            &to_tcvn,
            ConvertOptions {
                src_charset: Charset::Tcvn3,
                dst_charset: Charset::Unicode,
                case_mode: CaseMode::Keep,
                strip_diacritics: false,
            },
        );
        assert_eq!(back, sample);
    }

    #[test]
    fn test_case_modes_and_strip_diacritics() {
        let sample = "tIếng việt đẹp";
        assert_eq!(
            convert_text(
                sample,
                ConvertOptions {
                    case_mode: CaseMode::Upper,
                    ..Default::default()
                }
            ),
            "TIẾNG VIỆT ĐẸP"
        );
        assert_eq!(
            convert_text(
                "TIẾNG VIỆT ĐẸP",
                ConvertOptions {
                    case_mode: CaseMode::Lower,
                    ..Default::default()
                }
            ),
            "tiếng việt đẹp"
        );
        assert_eq!(
            convert_text(
                sample,
                ConvertOptions {
                    case_mode: CaseMode::Title,
                    ..Default::default()
                }
            ),
            "Tiếng Việt Đẹp"
        );
        assert_eq!(
            convert_text(
                "Tiếng Việt Đẹp",
                ConvertOptions {
                    strip_diacritics: true,
                    ..Default::default()
                }
            ),
            "Tieng Viet Dep"
        );
    }
}
