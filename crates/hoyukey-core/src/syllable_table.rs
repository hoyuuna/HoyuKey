// hoyukey-core: Vietnamese syllable & phonotactics tables

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i16)]
#[allow(non_camel_case_types)]
pub enum VnLexiName {
    vnl_nonVnChar = -1,
    vnl_A = 0, vnl_a, vnl_A1, vnl_a1, vnl_A2, vnl_a2, vnl_A3, vnl_a3, vnl_A4, vnl_a4, vnl_A5, vnl_a5,
    vnl_Ar, vnl_ar, vnl_Ar1, vnl_ar1, vnl_Ar2, vnl_ar2, vnl_Ar3, vnl_ar3, vnl_Ar4, vnl_ar4, vnl_Ar5, vnl_ar5,
    vnl_Ab, vnl_ab, vnl_Ab1, vnl_ab1, vnl_Ab2, vnl_ab2, vnl_Ab3, vnl_ab3, vnl_Ab4, vnl_ab4, vnl_Ab5, vnl_ab5,
    vnl_B, vnl_b, vnl_C, vnl_c,
    vnl_D, vnl_d, vnl_DD, vnl_dd,
    vnl_E, vnl_e, vnl_E1, vnl_e1, vnl_E2, vnl_e2, vnl_E3, vnl_e3, vnl_E4, vnl_e4, vnl_E5, vnl_e5,
    vnl_Er, vnl_er, vnl_Er1, vnl_er1, vnl_Er2, vnl_er2, vnl_Er3, vnl_er3, vnl_Er4, vnl_er4, vnl_Er5, vnl_er5,
    vnl_F, vnl_f, vnl_G, vnl_g, vnl_H, vnl_h,
    vnl_I, vnl_i, vnl_I1, vnl_i1, vnl_I2, vnl_i2, vnl_I3, vnl_i3, vnl_I4, vnl_i4, vnl_I5, vnl_i5,
    vnl_J, vnl_j, vnl_K, vnl_k, vnl_L, vnl_l, vnl_M, vnl_m, vnl_N, vnl_n,
    vnl_O, vnl_o, vnl_O1, vnl_o1, vnl_O2, vnl_o2, vnl_O3, vnl_o3, vnl_O4, vnl_o4, vnl_O5, vnl_o5,
    vnl_Or, vnl_or, vnl_Or1, vnl_or1, vnl_Or2, vnl_or2, vnl_Or3, vnl_or3, vnl_Or4, vnl_or4, vnl_Or5, vnl_or5,
    vnl_Oh, vnl_oh, vnl_Oh1, vnl_oh1, vnl_Oh2, vnl_oh2, vnl_Oh3, vnl_oh3, vnl_Oh4, vnl_oh4, vnl_Oh5, vnl_oh5,
    vnl_P, vnl_p, vnl_Q, vnl_q, vnl_R, vnl_r, vnl_S, vnl_s, vnl_T, vnl_t,
    vnl_U, vnl_u, vnl_U1, vnl_u1, vnl_U2, vnl_u2, vnl_U3, vnl_u3, vnl_U4, vnl_u4, vnl_U5, vnl_u5,
    vnl_Uh, vnl_uh, vnl_Uh1, vnl_uh1, vnl_Uh2, vnl_uh2, vnl_Uh3, vnl_uh3, vnl_Uh4, vnl_uh4, vnl_Uh5, vnl_uh5,
    vnl_V, vnl_v, vnl_W, vnl_w, vnl_X, vnl_x,
    vnl_Y, vnl_y, vnl_Y1, vnl_y1, vnl_Y2, vnl_y2, vnl_Y3, vnl_y3, vnl_Y4, vnl_y4, vnl_Y5, vnl_y5,
    vnl_Z, vnl_z,
}

impl VnLexiName {
    pub fn is_upper(self) -> bool {
        let v = self as i16;
        v >= 0 && (v & 1) == 0
    }

    pub fn to_lower(self) -> Self {
        if self == Self::vnl_nonVnChar {
            return self;
        }
        if self.is_upper() {
            Self::from_i16(self as i16 + 1)
        } else {
            self
        }
    }

    pub fn change_case(self) -> Self {
        if self == Self::vnl_nonVnChar {
            return self;
        }
        if self.is_upper() {
            Self::from_i16(self as i16 + 1)
        } else {
            Self::from_i16(self as i16 - 1)
        }
    }

    pub fn is_vowel(self) -> bool {
        matches!(
            self.to_lower().no_tone(),
            Self::vnl_a
                | Self::vnl_ar
                | Self::vnl_ab
                | Self::vnl_e
                | Self::vnl_er
                | Self::vnl_i
                | Self::vnl_o
                | Self::vnl_or
                | Self::vnl_oh
                | Self::vnl_u
                | Self::vnl_uh
                | Self::vnl_y
        )
    }

    pub fn no_tone(self) -> Self {
        let v = self as i16;
        let is_up = self.is_upper();
        let lower = if is_up { v + 1 } else { v };
        let base_lower = match lower {
            1..=11 if lower % 2 == 1 => 1,
            13..=23 if lower % 2 == 1 => 13,
            25..=35 if lower % 2 == 1 => 25,
            45..=55 if lower % 2 == 1 => 45,
            57..=67 if lower % 2 == 1 => 57,
            75..=85 if lower % 2 == 1 => 75,
            97..=107 if lower % 2 == 1 => 97,
            109..=119 if lower % 2 == 1 => 109,
            121..=131 if lower % 2 == 1 => 121,
            143..=153 if lower % 2 == 1 => 143,
            155..=165 if lower % 2 == 1 => 155,
            173..=183 if lower % 2 == 1 => 173,
            _ => lower,
        };
        Self::from_i16(if is_up && base_lower > 0 {
            base_lower - 1
        } else {
            base_lower
        })
    }

    pub fn tone_of(self) -> u8 {
        let lower = self.to_lower() as i16;
        let base = self.to_lower().no_tone() as i16;
        if lower >= base && base >= 0 && self.is_vowel() {
            ((lower - base) / 2) as u8
        } else {
            0
        }
    }

    pub fn root_char(self) -> Self {
        let is_up = self.is_upper();
        let lower = self.to_lower().no_tone();
        let root_lower = match lower {
            Self::vnl_ar | Self::vnl_ab => Self::vnl_a,
            Self::vnl_er => Self::vnl_e,
            Self::vnl_or | Self::vnl_oh => Self::vnl_o,
            Self::vnl_uh => Self::vnl_u,
            Self::vnl_dd => Self::vnl_d,
            other => other,
        };
        if is_up {
            root_lower.change_case()
        } else {
            root_lower
        }
    }

    pub fn with_tone_and_caps(self, caps: bool, tone: u8) -> char {
        use crate::vietnamese::{get_vietnamese_vowel, Tone, VowelMod};
        let t = match tone {
            1 => Tone::Acute,
            2 => Tone::Grave,
            3 => Tone::Hook,
            4 => Tone::Tilde,
            5 => Tone::Dot,
            _ => Tone::None,
        };
        let lower = self.to_lower().no_tone();
        let (base, vmod) = match lower {
            Self::vnl_a => ('a', VowelMod::None),
            Self::vnl_ar => ('a', VowelMod::Hat),
            Self::vnl_ab => ('a', VowelMod::Breve),
            Self::vnl_e => ('e', VowelMod::None),
            Self::vnl_er => ('e', VowelMod::Hat),
            Self::vnl_i => ('i', VowelMod::None),
            Self::vnl_o => ('o', VowelMod::None),
            Self::vnl_or => ('o', VowelMod::Hat),
            Self::vnl_oh => ('o', VowelMod::Horn),
            Self::vnl_u => ('u', VowelMod::None),
            Self::vnl_uh => ('u', VowelMod::Horn),
            Self::vnl_y => ('y', VowelMod::None),
            Self::vnl_b => return if caps { 'B' } else { 'b' },
            Self::vnl_c => return if caps { 'C' } else { 'c' },
            Self::vnl_d => return if caps { 'D' } else { 'd' },
            Self::vnl_dd => return if caps { 'Đ' } else { 'đ' },
            Self::vnl_f => return if caps { 'F' } else { 'f' },
            Self::vnl_g => return if caps { 'G' } else { 'g' },
            Self::vnl_h => return if caps { 'H' } else { 'h' },
            Self::vnl_j => return if caps { 'J' } else { 'j' },
            Self::vnl_k => return if caps { 'K' } else { 'k' },
            Self::vnl_l => return if caps { 'L' } else { 'l' },
            Self::vnl_m => return if caps { 'M' } else { 'm' },
            Self::vnl_n => return if caps { 'N' } else { 'n' },
            Self::vnl_p => return if caps { 'P' } else { 'p' },
            Self::vnl_q => return if caps { 'Q' } else { 'q' },
            Self::vnl_r => return if caps { 'R' } else { 'r' },
            Self::vnl_s => return if caps { 'S' } else { 's' },
            Self::vnl_t => return if caps { 'T' } else { 't' },
            Self::vnl_v => return if caps { 'V' } else { 'v' },
            Self::vnl_w => return if caps { 'W' } else { 'w' },
            Self::vnl_x => return if caps { 'X' } else { 'x' },
            Self::vnl_z => return if caps { 'Z' } else { 'z' },
            Self::vnl_nonVnChar => return '\0',
            _ => return '\0',
        };
        let b = if caps { base.to_ascii_uppercase() } else { base };
        get_vietnamese_vowel(b, vmod, t).unwrap_or(b)
    }

    pub fn from_i16(v: i16) -> Self {
        if v < 0 || v > Self::vnl_z as i16 {
            Self::vnl_nonVnChar
        } else {
            // Safety: all discriminants from -1..=vnl_z are contiguous
            unsafe { std::mem::transmute::<i16, Self>(v) }
        }
    }
}

pub fn ascii_to_vn_lexi(c: char) -> VnLexiName {
    match c {
        'A' => VnLexiName::vnl_A,
        'a' => VnLexiName::vnl_a,
        'B' => VnLexiName::vnl_B,
        'b' => VnLexiName::vnl_b,
        'C' => VnLexiName::vnl_C,
        'c' => VnLexiName::vnl_c,
        'D' => VnLexiName::vnl_D,
        'd' => VnLexiName::vnl_d,
        'E' => VnLexiName::vnl_E,
        'e' => VnLexiName::vnl_e,
        'F' => VnLexiName::vnl_F,
        'f' => VnLexiName::vnl_f,
        'G' => VnLexiName::vnl_G,
        'g' => VnLexiName::vnl_g,
        'H' => VnLexiName::vnl_H,
        'h' => VnLexiName::vnl_h,
        'I' => VnLexiName::vnl_I,
        'i' => VnLexiName::vnl_i,
        'J' => VnLexiName::vnl_J,
        'j' => VnLexiName::vnl_j,
        'K' => VnLexiName::vnl_K,
        'k' => VnLexiName::vnl_k,
        'L' => VnLexiName::vnl_L,
        'l' => VnLexiName::vnl_l,
        'M' => VnLexiName::vnl_M,
        'm' => VnLexiName::vnl_m,
        'N' => VnLexiName::vnl_N,
        'n' => VnLexiName::vnl_n,
        'O' => VnLexiName::vnl_O,
        'o' => VnLexiName::vnl_o,
        'P' => VnLexiName::vnl_P,
        'p' => VnLexiName::vnl_p,
        'Q' => VnLexiName::vnl_Q,
        'q' => VnLexiName::vnl_q,
        'R' => VnLexiName::vnl_R,
        'r' => VnLexiName::vnl_r,
        'S' => VnLexiName::vnl_S,
        's' => VnLexiName::vnl_s,
        'T' => VnLexiName::vnl_T,
        't' => VnLexiName::vnl_t,
        'U' => VnLexiName::vnl_U,
        'u' => VnLexiName::vnl_u,
        'V' => VnLexiName::vnl_V,
        'v' => VnLexiName::vnl_v,
        'W' => VnLexiName::vnl_W,
        'w' => VnLexiName::vnl_w,
        'X' => VnLexiName::vnl_X,
        'x' => VnLexiName::vnl_x,
        'Y' => VnLexiName::vnl_Y,
        'y' => VnLexiName::vnl_y,
        'Z' => VnLexiName::vnl_Z,
        'z' => VnLexiName::vnl_z,
        'À' => VnLexiName::vnl_A2,
        'Á' => VnLexiName::vnl_A1,
        'Â' => VnLexiName::vnl_Ar,
        'Ã' => VnLexiName::vnl_A4,
        'È' => VnLexiName::vnl_E2,
        'É' => VnLexiName::vnl_E1,
        'Ê' => VnLexiName::vnl_Er,
        'Ì' => VnLexiName::vnl_I2,
        'Í' => VnLexiName::vnl_I1,
        'Ò' => VnLexiName::vnl_O2,
        'Ó' => VnLexiName::vnl_O1,
        'Ô' => VnLexiName::vnl_Or,
        'Õ' => VnLexiName::vnl_O4,
        'Ù' => VnLexiName::vnl_U2,
        'Ú' => VnLexiName::vnl_U1,
        'Ý' => VnLexiName::vnl_Y1,
        'à' => VnLexiName::vnl_a2,
        'á' => VnLexiName::vnl_a1,
        'â' => VnLexiName::vnl_ar,
        'ã' => VnLexiName::vnl_a4,
        'è' => VnLexiName::vnl_e2,
        'é' => VnLexiName::vnl_e1,
        'ê' => VnLexiName::vnl_er,
        'ì' => VnLexiName::vnl_i2,
        'í' => VnLexiName::vnl_i1,
        'ò' => VnLexiName::vnl_o2,
        'ó' => VnLexiName::vnl_o1,
        'ô' => VnLexiName::vnl_or,
        'õ' => VnLexiName::vnl_o4,
        'ù' => VnLexiName::vnl_u2,
        'ú' => VnLexiName::vnl_u1,
        'ý' => VnLexiName::vnl_y1,
        _ => VnLexiName::vnl_nonVnChar,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
pub enum VowelSeq {
    vs_nil = -1,
    vs_a = 0,
    vs_ar, vs_ab, vs_e, vs_er, vs_i, vs_o, vs_or, vs_oh, vs_u, vs_uh, vs_y,
    vs_ai, vs_ao, vs_au, vs_ay, vs_aru, vs_ary, vs_eo, vs_eu, vs_eru,
    vs_ia, vs_ie, vs_ier, vs_iu, vs_oa, vs_oab, vs_oe, vs_oi, vs_ori, vs_ohi,
    vs_ua, vs_uar, vs_ue, vs_uer, vs_ui, vs_uo, vs_uor, vs_uoh, vs_uu, vs_uy,
    vs_uha, vs_uhi, vs_uho, vs_uhoh, vs_uhu, vs_ye, vs_yer,
    vs_ieu, vs_ieru, vs_oai, vs_oay, vs_oeo, vs_uay, vs_uary,
    vs_uoi, vs_uou, vs_uori, vs_uohi, vs_uohu,
    vs_uya, vs_uye, vs_uyer, vs_uyu,
    vs_uhoi, vs_uhou, vs_uhohi, vs_uhohu, vs_yeu, vs_yeru,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
pub enum ConSeq {
    cs_nil = -1,
    cs_b = 0,
    cs_c, cs_ch, cs_d, cs_dd, cs_dz, cs_g, cs_gh, cs_gi, cs_gin,
    cs_h, cs_k, cs_kh, cs_l, cs_m, cs_n, cs_ng, cs_ngh, cs_nh,
    cs_p, cs_ph, cs_q, cs_qu, cs_r, cs_s, cs_t, cs_th, cs_tr, cs_v, cs_x,
}

#[derive(Debug, Clone, Copy)]
pub struct VowelSeqInfo {
    pub len: usize,
    pub complete: bool,
    pub con_suffix: bool,
    pub v: [VnLexiName; 3],
    pub sub: [VowelSeq; 3],
    pub roof_pos: i8,
    pub with_roof: VowelSeq,
    pub hook_pos: i8,
    pub with_hook: VowelSeq,
}

use VnLexiName::*;
use VowelSeq::*;
use ConSeq::*;

pub const VSEQ_LIST: &[VowelSeqInfo] = &[
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_a, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_a, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_ar, hook_pos: -1, with_hook: vs_ab },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_ar, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_ar, vs_nil, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_ab },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_ab, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_ab, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_ar, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_e, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_e, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_er, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_er, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_er, vs_nil, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_i, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_i, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_o, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_o, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_or, hook_pos: -1, with_hook: vs_oh },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_or, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_or, vs_nil, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_oh },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_oh, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_oh, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_or, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_u, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_u, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_uh },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_uh, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_uh, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 1, complete: true, con_suffix: true, v: [vnl_y, vnl_nonVnChar, vnl_nonVnChar], sub: [vs_y, vs_nil, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_a, vnl_i, vnl_nonVnChar], sub: [vs_a, vs_ai, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_a, vnl_o, vnl_nonVnChar], sub: [vs_a, vs_ao, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_a, vnl_u, vnl_nonVnChar], sub: [vs_a, vs_au, vs_nil], roof_pos: -1, with_roof: vs_aru, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_a, vnl_y, vnl_nonVnChar], sub: [vs_a, vs_ay, vs_nil], roof_pos: -1, with_roof: vs_ary, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_ar, vnl_u, vnl_nonVnChar], sub: [vs_ar, vs_aru, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_ar, vnl_y, vnl_nonVnChar], sub: [vs_ar, vs_ary, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_e, vnl_o, vnl_nonVnChar], sub: [vs_e, vs_eo, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: false, con_suffix: false, v: [vnl_e, vnl_u, vnl_nonVnChar], sub: [vs_e, vs_eu, vs_nil], roof_pos: -1, with_roof: vs_eru, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_er, vnl_u, vnl_nonVnChar], sub: [vs_er, vs_eru, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_i, vnl_a, vnl_nonVnChar], sub: [vs_i, vs_ia, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [vnl_i, vnl_e, vnl_nonVnChar], sub: [vs_i, vs_ie, vs_nil], roof_pos: -1, with_roof: vs_ier, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_i, vnl_er, vnl_nonVnChar], sub: [vs_i, vs_ier, vs_nil], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_i, vnl_u, vnl_nonVnChar], sub: [vs_i, vs_iu, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_o, vnl_a, vnl_nonVnChar], sub: [vs_o, vs_oa, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_oab },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_o, vnl_ab, vnl_nonVnChar], sub: [vs_o, vs_oab, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_o, vnl_e, vnl_nonVnChar], sub: [vs_o, vs_oe, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_o, vnl_i, vnl_nonVnChar], sub: [vs_o, vs_oi, vs_nil], roof_pos: -1, with_roof: vs_ori, hook_pos: -1, with_hook: vs_ohi },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_or, vnl_i, vnl_nonVnChar], sub: [vs_or, vs_ori, vs_nil], roof_pos: 0, with_roof: vs_nil, hook_pos: -1, with_hook: vs_ohi },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_oh, vnl_i, vnl_nonVnChar], sub: [vs_oh, vs_ohi, vs_nil], roof_pos: -1, with_roof: vs_ori, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_u, vnl_a, vnl_nonVnChar], sub: [vs_u, vs_ua, vs_nil], roof_pos: -1, with_roof: vs_uar, hook_pos: -1, with_hook: vs_uha },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_u, vnl_ar, vnl_nonVnChar], sub: [vs_u, vs_uar, vs_nil], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [vnl_u, vnl_e, vnl_nonVnChar], sub: [vs_u, vs_ue, vs_nil], roof_pos: -1, with_roof: vs_uer, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_u, vnl_er, vnl_nonVnChar], sub: [vs_u, vs_uer, vs_nil], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_u, vnl_i, vnl_nonVnChar], sub: [vs_u, vs_ui, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_uhi },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [vnl_u, vnl_o, vnl_nonVnChar], sub: [vs_u, vs_uo, vs_nil], roof_pos: -1, with_roof: vs_uor, hook_pos: -1, with_hook: vs_uho },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_u, vnl_or, vnl_nonVnChar], sub: [vs_u, vs_uor, vs_nil], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_uoh },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_u, vnl_oh, vnl_nonVnChar], sub: [vs_u, vs_uoh, vs_nil], roof_pos: -1, with_roof: vs_uor, hook_pos: 1, with_hook: vs_uhoh },
    VowelSeqInfo { len: 2, complete: false, con_suffix: false, v: [vnl_u, vnl_u, vnl_nonVnChar], sub: [vs_u, vs_uu, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_uhu },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_u, vnl_y, vnl_nonVnChar], sub: [vs_u, vs_uy, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_uh, vnl_a, vnl_nonVnChar], sub: [vs_uh, vs_uha, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_uh, vnl_i, vnl_nonVnChar], sub: [vs_uh, vs_uhi, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [vnl_uh, vnl_o, vnl_nonVnChar], sub: [vs_uh, vs_uho, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_uhoh },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_uh, vnl_oh, vnl_nonVnChar], sub: [vs_uh, vs_uhoh, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: false, v: [vnl_uh, vnl_u, vnl_nonVnChar], sub: [vs_uh, vs_uhu, vs_nil], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: false, con_suffix: true, v: [vnl_y, vnl_e, vnl_nonVnChar], sub: [vs_y, vs_ye, vs_nil], roof_pos: -1, with_roof: vs_yer, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 2, complete: true, con_suffix: true, v: [vnl_y, vnl_er, vnl_nonVnChar], sub: [vs_y, vs_yer, vs_nil], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_i, vnl_e, vnl_u], sub: [vs_i, vs_ie, vs_ieu], roof_pos: -1, with_roof: vs_ieru, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_i, vnl_er, vnl_u], sub: [vs_i, vs_ier, vs_ieru], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_o, vnl_a, vnl_i], sub: [vs_o, vs_oa, vs_oai], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_o, vnl_a, vnl_y], sub: [vs_o, vs_oa, vs_oay], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_o, vnl_e, vnl_o], sub: [vs_o, vs_oe, vs_oeo], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_u, vnl_a, vnl_y], sub: [vs_u, vs_ua, vs_uay], roof_pos: -1, with_roof: vs_uary, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_u, vnl_ar, vnl_y], sub: [vs_u, vs_uar, vs_uary], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_u, vnl_o, vnl_i], sub: [vs_u, vs_uo, vs_uoi], roof_pos: -1, with_roof: vs_uori, hook_pos: -1, with_hook: vs_uhoi },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_u, vnl_o, vnl_u], sub: [vs_u, vs_uo, vs_uou], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_uhou },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_u, vnl_or, vnl_i], sub: [vs_u, vs_uor, vs_uori], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_uohi },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_u, vnl_oh, vnl_i], sub: [vs_u, vs_uoh, vs_uohi], roof_pos: -1, with_roof: vs_uori, hook_pos: 1, with_hook: vs_uhohi },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_u, vnl_oh, vnl_u], sub: [vs_u, vs_uoh, vs_uohu], roof_pos: -1, with_roof: vs_nil, hook_pos: 1, with_hook: vs_uhohu },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_u, vnl_y, vnl_a], sub: [vs_u, vs_uy, vs_uya], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: false, con_suffix: true, v: [vnl_u, vnl_y, vnl_e], sub: [vs_u, vs_uy, vs_uye], roof_pos: -1, with_roof: vs_uyer, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: true, v: [vnl_u, vnl_y, vnl_er], sub: [vs_u, vs_uy, vs_uyer], roof_pos: 2, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_u, vnl_y, vnl_u], sub: [vs_u, vs_uy, vs_uyu], roof_pos: -1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_uh, vnl_o, vnl_i], sub: [vs_uh, vs_uho, vs_uhoi], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_uhohi },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_uh, vnl_o, vnl_u], sub: [vs_uh, vs_uho, vs_uhou], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_uhohu },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_uh, vnl_oh, vnl_i], sub: [vs_uh, vs_uhoh, vs_uhohi], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_uh, vnl_oh, vnl_u], sub: [vs_uh, vs_uhoh, vs_uhohu], roof_pos: -1, with_roof: vs_nil, hook_pos: 0, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: false, con_suffix: false, v: [vnl_y, vnl_e, vnl_u], sub: [vs_y, vs_ye, vs_yeu], roof_pos: -1, with_roof: vs_yeru, hook_pos: -1, with_hook: vs_nil },
    VowelSeqInfo { len: 3, complete: true, con_suffix: false, v: [vnl_y, vnl_er, vnl_u], sub: [vs_y, vs_yer, vs_yeru], roof_pos: 1, with_roof: vs_nil, hook_pos: -1, with_hook: vs_nil },
];

#[derive(Debug, Clone, Copy)]
pub struct ConSeqInfo {
    pub len: usize,
    pub c: [VnLexiName; 3],
    pub suffix: bool,
}

pub const CSEQ_LIST: &[ConSeqInfo] = &[
    ConSeqInfo { len: 1, c: [vnl_b, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_c, vnl_nonVnChar, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 2, c: [vnl_c, vnl_h, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 1, c: [vnl_d, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_dd, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_d, vnl_z, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_g, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_g, vnl_h, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_g, vnl_i, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 3, c: [vnl_g, vnl_i, vnl_n], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_h, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_k, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_k, vnl_h, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_l, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_m, vnl_nonVnChar, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 1, c: [vnl_n, vnl_nonVnChar, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 2, c: [vnl_n, vnl_g, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 3, c: [vnl_n, vnl_g, vnl_h], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_n, vnl_h, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 1, c: [vnl_p, vnl_nonVnChar, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 2, c: [vnl_p, vnl_h, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_q, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_q, vnl_u, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_r, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_s, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_t, vnl_nonVnChar, vnl_nonVnChar], suffix: true },
    ConSeqInfo { len: 2, c: [vnl_t, vnl_h, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 2, c: [vnl_t, vnl_r, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_v, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
    ConSeqInfo { len: 1, c: [vnl_x, vnl_nonVnChar, vnl_nonVnChar], suffix: false },
];

pub const VC_PAIRS: &[(VowelSeq, ConSeq)] = &[
    (vs_a, cs_c), (vs_a, cs_ch), (vs_a, cs_m), (vs_a, cs_n), (vs_a, cs_ng), (vs_a, cs_nh), (vs_a, cs_p), (vs_a, cs_t),
    (vs_ar, cs_c), (vs_ar, cs_m), (vs_ar, cs_n), (vs_ar, cs_ng), (vs_ar, cs_p), (vs_ar, cs_t),
    (vs_ab, cs_c), (vs_ab, cs_m), (vs_ab, cs_n), (vs_ab, cs_ng), (vs_ab, cs_p), (vs_ab, cs_t),
    (vs_e, cs_c), (vs_e, cs_ch), (vs_e, cs_m), (vs_e, cs_n), (vs_e, cs_ng), (vs_e, cs_nh), (vs_e, cs_p), (vs_e, cs_t),
    (vs_er, cs_c), (vs_er, cs_ch), (vs_er, cs_m), (vs_er, cs_n), (vs_er, cs_nh), (vs_er, cs_p), (vs_er, cs_t),
    (vs_i, cs_c), (vs_i, cs_ch), (vs_i, cs_m), (vs_i, cs_n), (vs_i, cs_nh), (vs_i, cs_p), (vs_i, cs_t),
    (vs_o, cs_c), (vs_o, cs_m), (vs_o, cs_n), (vs_o, cs_ng), (vs_o, cs_p), (vs_o, cs_t),
    (vs_or, cs_c), (vs_or, cs_m), (vs_or, cs_n), (vs_or, cs_ng), (vs_or, cs_p), (vs_or, cs_t),
    (vs_oh, cs_m), (vs_oh, cs_n), (vs_oh, cs_p), (vs_oh, cs_t),
    (vs_u, cs_c), (vs_u, cs_m), (vs_u, cs_n), (vs_u, cs_ng), (vs_u, cs_p), (vs_u, cs_t),
    (vs_uh, cs_c), (vs_uh, cs_m), (vs_uh, cs_n), (vs_uh, cs_ng), (vs_uh, cs_t),
    (vs_y, cs_t),
    (vs_ie, cs_c), (vs_ie, cs_m), (vs_ie, cs_n), (vs_ie, cs_ng), (vs_ie, cs_p), (vs_ie, cs_t),
    (vs_ier, cs_c), (vs_ier, cs_m), (vs_ier, cs_n), (vs_ier, cs_ng), (vs_ier, cs_p), (vs_ier, cs_t),
    (vs_oa, cs_c), (vs_oa, cs_ch), (vs_oa, cs_m), (vs_oa, cs_n), (vs_oa, cs_ng), (vs_oa, cs_nh), (vs_oa, cs_p), (vs_oa, cs_t),
    (vs_oab, cs_c), (vs_oab, cs_m), (vs_oab, cs_n), (vs_oab, cs_ng), (vs_oab, cs_t),
    (vs_oe, cs_n), (vs_oe, cs_t),
    (vs_ua, cs_n), (vs_ua, cs_ng), (vs_ua, cs_t),
    (vs_uar, cs_n), (vs_uar, cs_ng), (vs_uar, cs_t),
    (vs_ue, cs_c), (vs_ue, cs_ch), (vs_ue, cs_n), (vs_ue, cs_nh),
    (vs_uer, cs_c), (vs_uer, cs_ch), (vs_uer, cs_n), (vs_uer, cs_nh),
    (vs_uo, cs_c), (vs_uo, cs_m), (vs_uo, cs_n), (vs_uo, cs_ng), (vs_uo, cs_p), (vs_uo, cs_t),
    (vs_uor, cs_c), (vs_uor, cs_m), (vs_uor, cs_n), (vs_uor, cs_ng), (vs_uor, cs_t),
    (vs_uho, cs_c), (vs_uho, cs_m), (vs_uho, cs_n), (vs_uho, cs_ng), (vs_uho, cs_p), (vs_uho, cs_t),
    (vs_uhoh, cs_c), (vs_uhoh, cs_m), (vs_uhoh, cs_n), (vs_uhoh, cs_ng), (vs_uhoh, cs_p), (vs_uhoh, cs_t),
    (vs_uy, cs_c), (vs_uy, cs_ch), (vs_uy, cs_n), (vs_uy, cs_nh), (vs_uy, cs_p), (vs_uy, cs_t),
    (vs_ye, cs_m), (vs_ye, cs_n), (vs_ye, cs_ng), (vs_ye, cs_p), (vs_ye, cs_t),
    (vs_yer, cs_m), (vs_yer, cs_n), (vs_yer, cs_ng), (vs_yer, cs_t),
    (vs_uye, cs_n), (vs_uye, cs_t),
    (vs_uyer, cs_n), (vs_uyer, cs_t),
];

pub fn lookup_vseq(v1: VnLexiName, v2: VnLexiName, v3: VnLexiName) -> VowelSeq {
    for (i, info) in VSEQ_LIST.iter().enumerate() {
        if info.v == [v1, v2, v3] {
            return unsafe { std::mem::transmute::<i8, VowelSeq>(i as i8) };
        }
    }
    VowelSeq::vs_nil
}

pub fn lookup_cseq(c1: VnLexiName, c2: VnLexiName, c3: VnLexiName) -> ConSeq {
    for (i, info) in CSEQ_LIST.iter().enumerate() {
        if info.c == [c1, c2, c3] {
            return unsafe { std::mem::transmute::<i8, ConSeq>(i as i8) };
        }
    }
    ConSeq::cs_nil
}

pub fn is_valid_cv(c: ConSeq, v: VowelSeq) -> bool {
    if c == cs_nil || v == vs_nil {
        return true;
    }
    let v_info = &VSEQ_LIST[v as usize];
    if (c == cs_gi && v_info.v[0] == vnl_i) || (c == cs_qu && v_info.v[0] == vnl_u) {
        return false;
    }
    if c == cs_k {
        return matches!(
            v,
            vs_e | vs_i | vs_y | vs_er | vs_eo | vs_eu | vs_eru | vs_ia | vs_ie | vs_ier | vs_ieu | vs_ieru
        );
    }
    true
}

pub fn is_valid_vc(v: VowelSeq, c: ConSeq) -> bool {
    if v == vs_nil || c == cs_nil {
        return true;
    }
    if !VSEQ_LIST[v as usize].con_suffix || !CSEQ_LIST[c as usize].suffix {
        return false;
    }
    VC_PAIRS.contains(&(v, c))
}

pub fn is_valid_cvc(c1: ConSeq, v: VowelSeq, c2: ConSeq) -> bool {
    if v == vs_nil {
        return c1 == cs_nil || c2 != cs_nil;
    }
    if c1 == cs_nil {
        return is_valid_vc(v, c2);
    }
    if c2 == cs_nil {
        return is_valid_cv(c1, v);
    }
    let ok_cv = is_valid_cv(c1, v);
    let ok_vc = is_valid_vc(v, c2);
    if ok_cv && ok_vc {
        return true;
    }
    if !ok_vc {
        if c1 == cs_qu && v == vs_y && (c2 == cs_n || c2 == cs_nh) {
            return true;
        }
        if c1 == cs_gi && (v == vs_e || v == vs_er) && (c2 == cs_n || c2 == cs_ng) {
            return true;
        }
    }
    false
}

const UNICODE_TABLE: &[char; 186] = &[
    'A', 'a', 'Á', 'á', 'À', 'à', 'Ả', 'ả', 'Ã', 'ã', 'Ạ', 'ạ',
    'Â', 'â', 'Ấ', 'ấ', 'Ầ', 'ầ', 'Ẩ', 'ẩ', 'Ẫ', 'ẫ', 'Ậ', 'ậ',
    'Ă', 'ă', 'Ắ', 'ắ', 'Ằ', 'ằ', 'Ẳ', 'ẳ', 'Ẵ', 'ẵ', 'Ặ', 'ặ',
    'B', 'b', 'C', 'c', 'D', 'd', 'Đ', 'đ',
    'E', 'e', 'É', 'é', 'È', 'è', 'Ẻ', 'ẻ', 'Ẽ', 'ẽ', 'Ẹ', 'ẹ',
    'Ê', 'ê', 'Ế', 'ế', 'Ề', 'ề', 'Ể', 'ể', 'Ễ', 'ễ', 'Ệ', 'ệ',
    'F', 'f', 'G', 'g', 'H', 'h',
    'I', 'i', 'Í', 'í', 'Ì', 'ì', 'Ỉ', 'ỉ', 'Ĩ', 'ĩ', 'Ị', 'ị',
    'J', 'j', 'K', 'k', 'L', 'l', 'M', 'm', 'N', 'n',
    'O', 'o', 'Ó', 'ó', 'Ò', 'ò', 'Ỏ', 'ỏ', 'Õ', 'õ', 'Ọ', 'ọ',
    'Ô', 'ô', 'Ố', 'ố', 'Ồ', 'ồ', 'Ổ', 'ổ', 'Ỗ', 'ỗ', 'Ộ', 'ộ',
    'Ơ', 'ơ', 'Ớ', 'ớ', 'Ờ', 'ờ', 'Ở', 'ở', 'Ỡ', 'ỡ', 'Ợ', 'ợ',
    'P', 'p', 'Q', 'q', 'R', 'r', 'S', 's', 'T', 't',
    'U', 'u', 'Ú', 'ú', 'Ù', 'ù', 'Ủ', 'ủ', 'Ũ', 'ũ', 'Ụ', 'ụ',
    'Ư', 'ư', 'Ứ', 'ứ', 'Ừ', 'ừ', 'Ử', 'ử', 'Ữ', 'ữ', 'Ự', 'ự',
    'V', 'v', 'W', 'w', 'X', 'x',
    'Y', 'y', 'Ý', 'ý', 'Ỳ', 'ỳ', 'Ỷ', 'ỷ', 'Ỹ', 'ỹ', 'Ỵ', 'ỵ',
    'Z', 'z',
];

pub fn unicode_table() -> &'static [char; 186] {
    UNICODE_TABLE
}

pub fn tcvn3_table() -> &'static [u8; 186] {
    TCVN3_TABLE
}

pub fn vni_win_table() -> &'static [u16; 186] {
    VNI_WIN_TABLE
}

const TCVN3_TABLE: &[u8; 186] = &[
    b'A', b'a', 0xB8, 0xB8, 0xB5, 0xB5, 0xB6, 0xB6, 0xB7, 0xB7, 0xB9, 0xB9, // a
    0xA2, 0xA9, 0xCA, 0xCA, 0xC7, 0xC7, 0xC8, 0xC8, 0xC9, 0xC9, 0xCB, 0xCB, // a^
    0xA1, 0xA8, 0xBE, 0xBE, 0xBB, 0xBB, 0xBC, 0xBC, 0xBD, 0xBD, 0xC6, 0xC6, // a(
    b'B', b'b', b'C', b'c', b'D', b'd', 0xA7, 0xAE,                         // B..dd
    b'E', b'e', 0xD0, 0xD0, 0xCC, 0xCC, 0xCE, 0xCE, 0xCF, 0xCF, 0xD1, 0xD1, // e
    0xA3, 0xAA, 0xD5, 0xD5, 0xD2, 0xD2, 0xD3, 0xD3, 0xD4, 0xD4, 0xD6, 0xD6, // e^
    b'F', b'f', b'G', b'g', b'H', b'h',
    b'I', b'i', 0xDD, 0xDD, 0xD7, 0xD7, 0xD8, 0xD8, 0xDC, 0xDC, 0xDE, 0xDE, // i
    b'J', b'j', b'K', b'k', b'L', b'l', b'M', b'm', b'N', b'n',
    b'O', b'o', 0xE3, 0xE3, 0xDF, 0xDF, 0xE1, 0xE1, 0xE2, 0xE2, 0xE4, 0xE4, // o
    0xA4, 0xAB, 0xE8, 0xE8, 0xE5, 0xE5, 0xE6, 0xE6, 0xE7, 0xE7, 0xE9, 0xE9, // o^
    0xA5, 0xAC, 0xED, 0xED, 0xEA, 0xEA, 0xEB, 0xEB, 0xEC, 0xEC, 0xEE, 0xEE, // o+
    b'P', b'p', b'Q', b'q', b'R', b'r', b'S', b's', b'T', b't',
    b'U', b'u', 0xF3, 0xF3, 0xEF, 0xEF, 0xF1, 0xF1, 0xF2, 0xF2, 0xF4, 0xF4, // u
    0xA6, 0xAD, 0xF8, 0xF8, 0xF5, 0xF5, 0xF6, 0xF6, 0xF7, 0xF7, 0xF9, 0xF9, // u+
    b'V', b'v', b'W', b'w', b'X', b'x',
    b'Y', b'y', 0xFD, 0xFD, 0xFA, 0xFA, 0xFB, 0xFB, 0xFC, 0xFC, 0xFE, 0xFE, // y
    b'Z', b'z',
];

const VNI_WIN_TABLE: &[u16; 186] = &[
    0x0041, 0x0061, 0xD941, 0xF961, 0xD841, 0xF861, 0xDB41, 0xFB61, 0xD541, 0xF561, 0xCF41, 0xEF61,
    0xC241, 0xE261, 0xC141, 0xE161, 0xC041, 0xE061, 0xC541, 0xE561, 0xC341, 0xE361, 0xC441, 0xE461,
    0xCA41, 0xEA61, 0xC941, 0xE961, 0xC841, 0xE861, 0xDA41, 0xFA61, 0xDC41, 0xFC61, 0xCB41, 0xEB61,
    0x0042, 0x0062, 0x0043, 0x0063, 0x0044, 0x0064, 0x00D1, 0x00F1,
    0x0045, 0x0065, 0xD945, 0xF965, 0xD845, 0xF865, 0xDB45, 0xFB65, 0xD545, 0xF565, 0xCF45, 0xEF65,
    0xC245, 0xE265, 0xC145, 0xE165, 0xC045, 0xE065, 0xC545, 0xE565, 0xC345, 0xE365, 0xC445, 0xE465,
    0x0046, 0x0066, 0x0047, 0x0067, 0x0048, 0x0068,
    0x0049, 0x0069, 0x00CD, 0x00ED, 0x00CC, 0x00EC, 0x00C6, 0x00E6, 0x00D3, 0x00F3, 0x00D2, 0x00F2,
    0x004A, 0x006A, 0x004B, 0x006B, 0x004C, 0x006C, 0x004D, 0x006D, 0x004E, 0x006E,
    0x004F, 0x006F, 0xD94F, 0xF96F, 0xD84F, 0xF86F, 0xDB4F, 0xFB6F, 0xD54F, 0xF56F, 0xCF4F, 0xEF6F,
    0xC24F, 0xE26F, 0xC14F, 0xE16F, 0xC04F, 0xE06F, 0xC54F, 0xE56F, 0xC34F, 0xE36F, 0xC44F, 0xE46F,
    0x00D4, 0x00F4, 0xD9D4, 0xF9F4, 0xD8D4, 0xF8F4, 0xDBD4, 0xFBF4, 0xD5D4, 0xF5F4, 0xCFD4, 0xEFF4,
    0x0050, 0x0070, 0x0051, 0x0071, 0x0052, 0x0072, 0x0053, 0x0073, 0x0054, 0x0074,
    0x0055, 0x0075, 0xD955, 0xF975, 0xD855, 0xF875, 0xDB55, 0xFB75, 0xD555, 0xF575, 0xCF55, 0xEF75,
    0x00D6, 0x00F6, 0xD9D6, 0xF9F6, 0xD8D6, 0xF8F6, 0xDBD6, 0xFBF6, 0xD5D6, 0xF5F6, 0xCFD6, 0xEFF6,
    0x0056, 0x0076, 0x0057, 0x0077, 0x0058, 0x0078,
    0x0059, 0x0079, 0xD959, 0xF979, 0xD859, 0xF879, 0xDB59, 0xFB79, 0xD559, 0xF579, 0x00CE, 0x00EE,
    0x005A, 0x007A,
];

fn lexi_table_index(sym: VnLexiName, caps: bool, tone: u8) -> Option<usize> {
    if sym == VnLexiName::vnl_nonVnChar {
        return None;
    }
    let mut idx = sym as i16;
    if caps {
        idx -= 1;
    }
    if tone != 0 {
        idx += (tone as i16) * 2;
    }
    if idx >= 0 && (idx as usize) < TCVN3_TABLE.len() {
        Some(idx as usize)
    } else {
        None
    }
}

pub fn encode_lexi(
    sym: VnLexiName,
    caps: bool,
    tone: u8,
    key_code: char,
    charset: crate::config::Charset,
) -> (char, Option<char>) {
    use crate::config::Charset;
    match charset {
        Charset::Unicode => {
            if sym != VnLexiName::vnl_nonVnChar {
                let c = sym.with_tone_and_caps(caps, tone);
                if c != '\0' {
                    return (c, None);
                }
            }
            (key_code, None)
        }
        Charset::Tcvn3 => {
            if let Some(idx) = lexi_table_index(sym, caps, tone) {
                (TCVN3_TABLE[idx] as char, None)
            } else {
                (key_code, None)
            }
        }
        Charset::VniWindows => {
            if let Some(idx) = lexi_table_index(sym, caps, tone) {
                let val = VNI_WIN_TABLE[idx];
                let c1 = (val & 0xFF) as u8 as char;
                let hi = (val >> 8) as u8;
                (c1, if hi != 0 { Some(hi as char) } else { None })
            } else {
                (key_code, None)
            }
        }
    }
}

pub fn encoded_len(
    sym: VnLexiName,
    caps: bool,
    tone: u8,
    key_code: char,
    charset: crate::config::Charset,
) -> usize {
    let (_, second) = encode_lexi(sym, caps, tone, key_code, charset);
    if second.is_some() { 2 } else { 1 }
}
