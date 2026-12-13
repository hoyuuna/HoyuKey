// hoyukey-core: Vietnamese IME state machine

use crate::config::Charset;
use crate::syllable_table::{
    ascii_to_vn_lexi, encode_lexi, encoded_len, is_valid_cv, is_valid_cvc, lookup_cseq,
    lookup_vseq, ConSeq, VnLexiName, VowelSeq, CSEQ_LIST, VSEQ_LIST,
};

const MAX_IME_BUFFER: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImeInputMethod {
    Telex,
    SimpleTelex,
    Vni,
}

#[derive(Debug, Clone, Copy)]
pub struct ImeOptions {
    pub viet_key: bool,
    pub input_method: ImeInputMethod,
    pub charset: Charset,
    pub free_marking: bool,
    pub modern_style: bool,
    pub spell_check_enabled: bool,
    pub auto_non_vn_restore: bool,
}

impl Default for ImeOptions {
    fn default() -> Self {
        Self {
            viet_key: true,
            input_method: ImeInputMethod::Telex,
            charset: Charset::Unicode,
            free_marking: true,
            modern_style: true,
            spell_check_enabled: true,
            auto_non_vn_restore: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum ImeKeyEvName {
    RoofAll,
    RoofA,
    RoofE,
    RoofO,
    HookAll,
    HookUo,
    HookU,
    HookO,
    Bowl,
    Dd,
    Tone(u8), // 0..=5
    TelexW,
    MapChar(VnLexiName),
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImeCharType {
    Vn,
    WordBreak,
    NonVn,
    Reset,
}

#[derive(Debug, Clone, Copy)]
struct ImeKeyEvent {
    ev_type: ImeKeyEvName,
    ch_type: ImeCharType,
    vn_sym: VnLexiName,
    key_code: char,
    tone: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VnWordForm {
    NonVn,
    Empty,
    C,
    V,
    Cv,
    Vc,
    Cvc,
}

#[derive(Debug, Clone, Copy)]
struct WordInfo {
    form: VnWordForm,
    c1_offset: isize,
    v_offset: isize,
    c2_offset: isize,
    vseq: VowelSeq,
    cseq: ConSeq,
    caps: bool,
    tone: u8,
    vn_sym: VnLexiName,
    key_code: char,
}

impl Default for WordInfo {
    fn default() -> Self {
        Self {
            form: VnWordForm::Empty,
            c1_offset: -1,
            v_offset: -1,
            c2_offset: -1,
            vseq: VowelSeq::vs_nil,
            cseq: ConSeq::cs_nil,
            caps: false,
            tone: 0,
            vn_sym: VnLexiName::vnl_nonVnChar,
            key_code: '\0',
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct KeyBufEntry {
    ev: ImeKeyEvent,
    converted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeOutput {
    pub backs: usize,
    pub text: String,
    pub modified: bool,
}

fn is_word_break_char(c: char) -> bool {
    matches!(
        c,
        ',' | ';' | ':' | '.' | '"' | '\'' | '!' | '?' | ' '
            | '<' | '>' | '=' | '+' | '-' | '*' | '/' | '\\'
            | '_' | '@' | '#' | '$' | '%' | '&' | '(' | ')' | '{' | '}' | '[' | ']' | '|'
    )
}

fn char_type(c: char) -> ImeCharType {
    if (c as u32) <= 32 {
        return ImeCharType::Reset;
    }
    if is_word_break_char(c) {
        return ImeCharType::WordBreak;
    }
    if matches!(c, 'j' | 'J' | 'f' | 'F' | 'w' | 'W') {
        return ImeCharType::NonVn;
    }
    if ascii_to_vn_lexi(c) != VnLexiName::vnl_nonVnChar {
        return ImeCharType::Vn;
    }
    ImeCharType::NonVn
}

fn key_to_symbol_event(c: char) -> ImeKeyEvent {
    let vn_sym = ascii_to_vn_lexi(c);
    let ch_type = char_type(c);
    let tone = if vn_sym != VnLexiName::vnl_nonVnChar && vn_sym.is_vowel() {
        vn_sym.tone_of()
    } else {
        0
    };
    ImeKeyEvent {
        ev_type: ImeKeyEvName::Normal,
        ch_type,
        vn_sym,
        key_code: c,
        tone,
    }
}

fn key_to_event(c: char, im: ImeInputMethod) -> ImeKeyEvent {
    let mut ev = key_to_symbol_event(c);
    let upper = c.to_ascii_uppercase();
    ev.ev_type = match im {
        ImeInputMethod::Telex => match upper {
            'Z' => ImeKeyEvName::Tone(0),
            'S' => ImeKeyEvName::Tone(1),
            'F' => ImeKeyEvName::Tone(2),
            'R' => ImeKeyEvName::Tone(3),
            'X' => ImeKeyEvName::Tone(4),
            'J' => ImeKeyEvName::Tone(5),
            'W' => ImeKeyEvName::TelexW,
            'A' => ImeKeyEvName::RoofA,
            'E' => ImeKeyEvName::RoofE,
            'O' => ImeKeyEvName::RoofO,
            'D' => ImeKeyEvName::Dd,
            _ => match c {
                '[' => ImeKeyEvName::MapChar(VnLexiName::vnl_oh),
                ']' => ImeKeyEvName::MapChar(VnLexiName::vnl_uh),
                '{' => ImeKeyEvName::MapChar(VnLexiName::vnl_Oh),
                '}' => ImeKeyEvName::MapChar(VnLexiName::vnl_Uh),
                _ => ImeKeyEvName::Normal,
            },
        },
        ImeInputMethod::SimpleTelex => match upper {
            'Z' => ImeKeyEvName::Tone(0),
            'S' => ImeKeyEvName::Tone(1),
            'F' => ImeKeyEvName::Tone(2),
            'R' => ImeKeyEvName::Tone(3),
            'X' => ImeKeyEvName::Tone(4),
            'J' => ImeKeyEvName::Tone(5),
            'W' => ImeKeyEvName::HookAll,
            'A' => ImeKeyEvName::RoofA,
            'E' => ImeKeyEvName::RoofE,
            'O' => ImeKeyEvName::RoofO,
            'D' => ImeKeyEvName::Dd,
            _ => ImeKeyEvName::Normal,
        },
        ImeInputMethod::Vni => match c {
            '0' => ImeKeyEvName::Tone(0),
            '1' => ImeKeyEvName::Tone(1),
            '2' => ImeKeyEvName::Tone(2),
            '3' => ImeKeyEvName::Tone(3),
            '4' => ImeKeyEvName::Tone(4),
            '5' => ImeKeyEvName::Tone(5),
            '6' => ImeKeyEvName::RoofAll,
            '7' => ImeKeyEvName::HookUo,
            '8' => ImeKeyEvName::Bowl,
            '9' => ImeKeyEvName::Dd,
            _ => ImeKeyEvName::Normal,
        },
    };
    if let ImeKeyEvName::Tone(t) = ev.ev_type {
        ev.tone = t;
    }
    if let ImeKeyEvName::MapChar(sym) = ev.ev_type {
        ev.vn_sym = sym;
        ev.ch_type = ImeCharType::Vn;
    }
    ev
}

#[derive(Debug, Clone)]
pub struct ImeEngine {
    pub options: ImeOptions,
    buffer: Vec<WordInfo>,
    key_strokes: Vec<KeyBufEntry>,
    current: isize,
    key_current: isize,
    change_pos: isize,
    backs: usize,
    single_mode: bool,
    reverted: bool,
    key_restored: bool,
    key_restoring: bool,
    output_written: bool,
    out_buf: String,
    used_as_map_char: bool,
}

impl Default for ImeEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ImeEngine {
    pub fn new() -> Self {
        Self {
            options: ImeOptions::default(),
            buffer: vec![WordInfo::default(); MAX_IME_BUFFER],
            key_strokes: vec![
                KeyBufEntry {
                    ev: key_to_symbol_event('\0'),
                    converted: false
                };
                MAX_IME_BUFFER
            ],
            current: -1,
            key_current: -1,
            change_pos: 0,
            backs: 0,
            single_mode: false,
            reverted: false,
            key_restored: false,
            key_restoring: false,
            output_written: false,
            out_buf: String::new(),
            used_as_map_char: false,
        }
    }

    pub fn reset(&mut self) {
        self.current = -1;
        self.key_current = -1;
        self.single_mode = false;
        self.used_as_map_char = false;
    }

    pub fn current_word_string(&self) -> String {
        if self.current < 0 {
            return String::new();
        }
        let mut start = self.current;
        while start >= 0 && self.buffer[start as usize].form != VnWordForm::Empty {
            start -= 1;
        }
        start += 1;
        let mut s = String::new();
        for i in start..=self.current {
            self.render_entry_into(self.buffer[i as usize], &mut s);
        }
        s
    }

    pub fn raw_word_string(&self) -> String {
        if self.key_current < 0 {
            return String::new();
        }
        let mut start = self.key_current;
        while start >= 0 && self.key_strokes[start as usize].ev.ch_type != ImeCharType::WordBreak {
            start -= 1;
        }
        start += 1;
        let mut s = String::new();
        for i in start..=self.key_current {
            s.push(self.key_strokes[i as usize].ev.key_code);
        }
        s
    }

    fn render_entry_into(&self, e: WordInfo, out: &mut String) {
        let (c1, c2) = encode_lexi(e.vn_sym, e.caps, e.tone, e.key_code, self.options.charset);
        out.push(c1);
        if let Some(c) = c2 {
            out.push(c);
        }
    }

    fn seq_steps(&self, first: isize, last: isize) -> usize {
        if last < first {
            return 0;
        }
        let mut steps = 0;
        for i in first..=last {
            let e = self.buffer[i as usize];
            steps += encoded_len(e.vn_sym, e.caps, e.tone, e.key_code, self.options.charset);
        }
        steps
    }

    fn prepare_buffer(&mut self) {
        if self.current + 10 >= MAX_IME_BUFFER as isize {
            let mut i = self.current;
            let mut count = 0;
            while i >= 0 && self.buffer[i as usize].form != VnWordForm::Empty {
                i -= 1;
                count += 1;
            }
            if count > MAX_IME_BUFFER / 2 {
                self.current = -1;
            } else {
                let start = (i + 1) as usize;
                for j in 0..count {
                    self.buffer[j] = self.buffer[start + j];
                }
                self.current = count as isize - 1;
            }
        }
        if self.key_current + 10 >= MAX_IME_BUFFER as isize {
            let mut i = self.key_current;
            let mut count = 0;
            while i >= 0 && self.key_strokes[i as usize].ev.ch_type != ImeCharType::WordBreak {
                i -= 1;
                count += 1;
            }
            if count > MAX_IME_BUFFER / 2 {
                self.key_current = -1;
            } else {
                let start = (i + 1) as usize;
                for j in 0..count {
                    self.key_strokes[j] = self.key_strokes[start + j];
                }
                self.key_current = count as isize - 1;
            }
        }
    }

    fn mark_change(&mut self, pos: isize) {
        if pos < self.change_pos {
            if pos >= 0 && self.change_pos > pos {
                self.backs += self.seq_steps(pos, self.change_pos - 1);
            }
            self.change_pos = pos;
        }
    }

    fn synch_key_stroke_buffer(&mut self) {
        if self.key_current >= 0 {
            self.key_current -= 1;
        }
        if self.current >= 0 && self.buffer[self.current as usize].form == VnWordForm::Empty {
            while self.key_current >= 0
                && self.key_strokes[self.key_current as usize].ev.ch_type != ImeCharType::WordBreak
            {
                self.key_current -= 1;
            }
        }
    }

    pub fn process_char(&mut self, ch: char) -> ImeOutput {
        self.prepare_buffer();
        self.backs = 0;
        self.change_pos = self.current + 1;
        self.output_written = false;
        self.reverted = false;
        self.key_restored = false;
        self.key_restoring = false;
        self.out_buf.clear();

        let mut ev = key_to_event(ch, self.options.input_method);
        let mut ret = match ev.ev_type {
            ImeKeyEvName::RoofAll
            | ImeKeyEvName::RoofA
            | ImeKeyEvName::RoofE
            | ImeKeyEvName::RoofO => self.process_roof(ev),
            ImeKeyEvName::HookAll
            | ImeKeyEvName::HookUo
            | ImeKeyEvName::HookU
            | ImeKeyEvName::HookO
            | ImeKeyEvName::Bowl => self.process_hook(ev),
            ImeKeyEvName::Dd => self.process_dd(ev),
            ImeKeyEvName::Tone(_) => self.process_tone(ev),
            ImeKeyEvName::TelexW => self.process_telex_w(ev),
            ImeKeyEvName::MapChar(_) => self.process_map_char(ev),
            ImeKeyEvName::Normal => self.process_append(ev),
        };

        if self.options.viet_key
            && self.current >= 0
            && self.buffer[self.current as usize].form == VnWordForm::NonVn
            && ev.ch_type == ImeCharType::Vn
            && (!self.options.spell_check_enabled || self.single_mode)
        {
            ret = self.process_no_spell_check(ev);
        }

        if self.current >= 0 && (self.key_current + 1) < MAX_IME_BUFFER as isize {
            ev.ch_type = char_type(ev.key_code);
            self.key_current += 1;
            self.key_strokes[self.key_current as usize] = KeyBufEntry {
                ev,
                converted: ret != 0 && !self.key_restored,
            };
        }

        if ret == 0 {
            return ImeOutput {
                backs: 0,
                text: String::new(),
                modified: false,
            };
        }

        if !self.output_written {
            let mut buf = String::new();
            for i in self.change_pos..=self.current {
                self.render_entry_into(self.buffer[i as usize], &mut buf);
            }
            self.out_buf = buf;
        }

        ImeOutput {
            backs: self.backs,
            text: self.out_buf.clone(),
            modified: true,
        }
    }

    pub fn process_backspace(&mut self) -> ImeOutput {
        if !self.options.viet_key || self.current < 0 {
            return ImeOutput {
                backs: 0,
                text: String::new(),
                modified: false,
            };
        }

        self.backs = 0;
        self.change_pos = self.current + 1;
        self.mark_change(self.current);

        let cur = self.current as usize;
        let cur_form = self.buffer[cur].form;
        if self.current == 0
            || matches!(cur_form, VnWordForm::Empty | VnWordForm::NonVn | VnWordForm::C)
            || matches!(
                self.buffer[cur - 1].form,
                VnWordForm::Empty | VnWordForm::NonVn | VnWordForm::C | VnWordForm::Cvc | VnWordForm::Vc
            )
            || self.buffer[cur].v_offset < 0
        {
            self.current -= 1;
            self.synch_key_stroke_buffer();
            return ImeOutput {
                backs: self.backs,
                text: String::new(),
                modified: self.backs > 1,
            };
        }

        let v_end = self.current - self.buffer[cur].v_offset;
        if v_end < 0 {
            self.current -= 1;
            self.synch_key_stroke_buffer();
            return ImeOutput {
                backs: self.backs,
                text: String::new(),
                modified: self.backs > 1,
            };
        }
        let vs = self.buffer[v_end as usize].vseq;
        let new_vs = self.buffer[cur - 1].vseq;
        if vs == VowelSeq::vs_nil || new_vs == VowelSeq::vs_nil {
            self.current -= 1;
            self.synch_key_stroke_buffer();
            return ImeOutput {
                backs: self.backs,
                text: String::new(),
                modified: self.backs > 1,
            };
        }
        let v_start = v_end - (VSEQ_LIST[vs as usize].len as isize - 1);
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == self.current) as isize;
        let new_tone_pos = v_start + self.get_tone_position(new_vs, true) as isize;
        if v_start < 0 || cur_tone_pos < 0 || new_tone_pos < 0 {
            self.current -= 1;
            self.synch_key_stroke_buffer();
            return ImeOutput {
                backs: self.backs,
                text: String::new(),
                modified: self.backs > 1,
            };
        }
        let tone = self.buffer[cur_tone_pos as usize].tone;

        if tone == 0
            || cur_tone_pos == new_tone_pos
            || (cur_tone_pos == self.current && self.buffer[cur].tone != 0)
        {
            self.current -= 1;
            self.synch_key_stroke_buffer();
            return ImeOutput {
                backs: self.backs,
                text: String::new(),
                modified: self.backs > 1,
            };
        }

        self.mark_change(new_tone_pos);
        self.buffer[new_tone_pos as usize].tone = tone;
        self.mark_change(cur_tone_pos);
        self.buffer[cur_tone_pos as usize].tone = 0;
        self.current -= 1;
        self.synch_key_stroke_buffer();

        let mut text = String::new();
        for i in self.change_pos..=self.current {
            self.render_entry_into(self.buffer[i as usize], &mut text);
        }
        ImeOutput {
            backs: self.backs,
            text,
            modified: true,
        }
    }

    fn process_no_spell_check(&mut self, ev: ImeKeyEvent) -> i32 {
        let cur = self.current as usize;
        if self.buffer[cur].vn_sym.is_vowel() {
            self.buffer[cur].form = VnWordForm::V;
            self.buffer[cur].v_offset = 0;
            self.buffer[cur].vseq =
                lookup_vseq(self.buffer[cur].vn_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
            self.buffer[cur].c1_offset = -1;
            self.buffer[cur].c2_offset = -1;
        } else {
            self.buffer[cur].form = VnWordForm::C;
            self.buffer[cur].c1_offset = 0;
            self.buffer[cur].c2_offset = -1;
            self.buffer[cur].v_offset = -1;
            self.buffer[cur].cseq =
                lookup_cseq(self.buffer[cur].vn_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
        }
        if ev.ev_type == ImeKeyEvName::Normal && self.buffer[cur].key_code.is_ascii_alphabetic() {
            return 0;
        }
        self.mark_change(self.current);
        1
    }

    fn get_tone_position(&self, vs: VowelSeq, terminated: bool) -> usize {
        if vs == VowelSeq::vs_nil {
            return 0;
        }
        let info = &VSEQ_LIST[vs as usize];
        if info.len == 1 {
            return 0;
        }
        if info.roof_pos != -1 {
            return info.roof_pos as usize;
        }
        if info.hook_pos != -1 {
            if matches!(vs, VowelSeq::vs_uhoh | VowelSeq::vs_uhohi | VowelSeq::vs_uhohu) {
                return 1;
            }
            return info.hook_pos as usize;
        }
        if info.len == 3 {
            return 1;
        }
        if self.options.modern_style
            && matches!(vs, VowelSeq::vs_oa | VowelSeq::vs_oe | VowelSeq::vs_uy)
        {
            return 1;
        }
        if terminated { 0 } else { 1 }
    }

    fn process_roof(&mut self, ev: ImeKeyEvent) -> i32 {
        if !self.options.viet_key || self.current < 0 || self.buffer[self.current as usize].v_offset < 0 {
            return self.process_append(ev);
        }

        let target = match ev.ev_type {
            ImeKeyEvName::RoofA => VnLexiName::vnl_ar,
            ImeKeyEvName::RoofE => VnLexiName::vnl_er,
            ImeKeyEvName::RoofO => VnLexiName::vnl_or,
            _ => VnLexiName::vnl_nonVnChar,
        };

        let cur = self.current as usize;
        let v_end = self.current - self.buffer[cur].v_offset;
        if v_end < 0 {
            return self.process_append(ev);
        }
        let vs = self.buffer[v_end as usize].vseq;
        if vs == VowelSeq::vs_nil {
            return self.process_append(ev);
        }
        let v_start = v_end - (VSEQ_LIST[vs as usize].len as isize - 1);
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == self.current) as isize;
        if v_start < 0 || cur_tone_pos < 0 {
            return self.process_append(ev);
        }
        let tone = self.buffer[cur_tone_pos as usize].tone;

        let mut double_change_uo = false;
        let mut new_vs = if matches!(
            vs,
            VowelSeq::vs_uho | VowelSeq::vs_uhoh | VowelSeq::vs_uhoi | VowelSeq::vs_uhohi
        ) {
            double_change_uo = true;
            lookup_vseq(
                VnLexiName::vnl_u,
                VnLexiName::vnl_or,
                VSEQ_LIST[vs as usize].v[2],
            )
        } else {
            VSEQ_LIST[vs as usize].with_roof
        };

        let mut roof_removed = false;
        if new_vs == VowelSeq::vs_nil {
            if VSEQ_LIST[vs as usize].roof_pos == -1 {
                return self.process_append(ev);
            }
            let change_pos = v_start + VSEQ_LIST[vs as usize].roof_pos as isize;
            let cur_ch = self.buffer[change_pos as usize].vn_sym;
            if target != VnLexiName::vnl_nonVnChar && cur_ch != target {
                return self.process_append(ev);
            }
            let new_ch = match cur_ch {
                VnLexiName::vnl_ar => VnLexiName::vnl_a,
                VnLexiName::vnl_er => VnLexiName::vnl_e,
                _ => VnLexiName::vnl_o,
            };
            if !self.options.free_marking && change_pos != self.current {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            self.buffer[change_pos as usize].vn_sym = new_ch;

            new_vs = match VSEQ_LIST[vs as usize].len {
                3 => lookup_vseq(
                    self.buffer[v_start as usize].vn_sym,
                    self.buffer[v_start as usize + 1].vn_sym,
                    self.buffer[v_start as usize + 2].vn_sym,
                ),
                2 => lookup_vseq(
                    self.buffer[v_start as usize].vn_sym,
                    self.buffer[v_start as usize + 1].vn_sym,
                    VnLexiName::vnl_nonVnChar,
                ),
                _ => lookup_vseq(
                    self.buffer[v_start as usize].vn_sym,
                    VnLexiName::vnl_nonVnChar,
                    VnLexiName::vnl_nonVnChar,
                ),
            };
            roof_removed = true;
        } else {
            let info = &VSEQ_LIST[new_vs as usize];
            if target != VnLexiName::vnl_nonVnChar && info.v[info.roof_pos as usize] != target {
                return self.process_append(ev);
            }
            let c1 = if self.buffer[cur].c1_offset != -1 {
                self.buffer[(self.current - self.buffer[cur].c1_offset) as usize].cseq
            } else {
                ConSeq::cs_nil
            };
            let c2 = if self.buffer[cur].c2_offset != -1 {
                self.buffer[(self.current - self.buffer[cur].c2_offset) as usize].cseq
            } else {
                ConSeq::cs_nil
            };
            if !is_valid_cvc(c1, new_vs, c2) {
                return self.process_append(ev);
            }
            let change_pos = if double_change_uo {
                v_start
            } else {
                v_start + info.roof_pos as isize
            };
            if !self.options.free_marking && change_pos != self.current {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            if double_change_uo {
                self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_u;
                self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_or;
            } else {
                self.buffer[change_pos as usize].vn_sym = info.v[info.roof_pos as usize];
            }
        }

        if new_vs == VowelSeq::vs_nil {
            return 1;
        }
        let info = &VSEQ_LIST[new_vs as usize];
        for i in 0..info.len {
            self.buffer[v_start as usize + i].vseq = info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == self.current) as isize;
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos as usize].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos as usize].tone = 0;
        }

        if roof_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }

        1
    }

    fn process_hook_with_uo(&mut self, ev: ImeKeyEvent) -> i32 {
        let cur = self.current as usize;
        if !self.options.free_marking && self.buffer[cur].v_offset != 0 {
            return self.process_append(ev);
        }

        let v_end = self.current - self.buffer[cur].v_offset;
        if v_end < 0 {
            return self.process_append(ev);
        }
        let vs = self.buffer[v_end as usize].vseq;
        if vs == VowelSeq::vs_nil {
            return self.process_append(ev);
        }
        let v_start = v_end - (VSEQ_LIST[vs as usize].len as isize - 1);
        let v = VSEQ_LIST[vs as usize].v;
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == self.current) as isize;
        if v_start < 0 || cur_tone_pos < 0 {
            return self.process_append(ev);
        }
        let tone = self.buffer[cur_tone_pos as usize].tone;

        let mut hook_removed = false;
        let new_vs;

        match ev.ev_type {
            ImeKeyEvName::HookU => {
                if v[0] == VnLexiName::vnl_u {
                    new_vs = VSEQ_LIST[vs as usize].with_hook;
                    self.mark_change(v_start);
                    self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_uh;
                } else {
                    new_vs = lookup_vseq(VnLexiName::vnl_u, VnLexiName::vnl_o, v[2]);
                    self.mark_change(v_start);
                    self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_u;
                    self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_o;
                    hook_removed = true;
                }
            }
            ImeKeyEvName::HookO => {
                if v[1] == VnLexiName::vnl_o || v[1] == VnLexiName::vnl_or {
                    if v_end == self.current
                        && VSEQ_LIST[vs as usize].len == 2
                        && self.buffer[cur].form == VnWordForm::Cv
                        && self.current >= 2
                        && self.buffer[cur - 2].cseq == ConSeq::cs_th
                    {
                        new_vs = VSEQ_LIST[vs as usize].with_hook;
                        self.mark_change(v_start + 1);
                        self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_oh;
                    } else {
                        new_vs = lookup_vseq(VnLexiName::vnl_uh, VnLexiName::vnl_oh, v[2]);
                        if v[0] == VnLexiName::vnl_u {
                            self.mark_change(v_start);
                            self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_uh;
                            self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_oh;
                        } else {
                            self.mark_change(v_start + 1);
                            self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_oh;
                        }
                    }
                } else {
                    new_vs = lookup_vseq(VnLexiName::vnl_u, VnLexiName::vnl_o, v[2]);
                    if v[0] == VnLexiName::vnl_uh {
                        self.mark_change(v_start);
                        self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_u;
                        self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_o;
                    } else {
                        self.mark_change(v_start + 1);
                        self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_o;
                    }
                    hook_removed = true;
                }
            }
            _ => {
                if v[0] == VnLexiName::vnl_u {
                    if v[1] == VnLexiName::vnl_o || v[1] == VnLexiName::vnl_or {
                        if (vs == VowelSeq::vs_uo || vs == VowelSeq::vs_uor)
                            && v_end == self.current
                            && self.buffer[cur].form == VnWordForm::Cv
                            && self.current >= 2
                            && self.buffer[cur - 2].cseq == ConSeq::cs_th
                        {
                            new_vs = VowelSeq::vs_uoh;
                            self.mark_change(v_start + 1);
                            self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_oh;
                        } else {
                            let tmp = VSEQ_LIST[vs as usize].with_hook;
                            self.mark_change(v_start);
                            self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_uh;
                            new_vs = VSEQ_LIST[tmp as usize].with_hook;
                            self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_oh;
                        }
                    } else {
                        new_vs = VSEQ_LIST[vs as usize].with_hook;
                        self.mark_change(v_start);
                        self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_uh;
                    }
                } else if v[1] == VnLexiName::vnl_o {
                    new_vs = VSEQ_LIST[vs as usize].with_hook;
                    self.mark_change(v_start + 1);
                    self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_oh;
                } else {
                    new_vs = lookup_vseq(VnLexiName::vnl_u, VnLexiName::vnl_o, v[2]);
                    self.mark_change(v_start);
                    self.buffer[v_start as usize].vn_sym = VnLexiName::vnl_u;
                    self.buffer[v_start as usize + 1].vn_sym = VnLexiName::vnl_o;
                    hook_removed = true;
                }
            }
        }

        if new_vs == VowelSeq::vs_nil {
            return 1;
        }
        let p = &VSEQ_LIST[new_vs as usize];
        for i in 0..p.len {
            self.buffer[v_start as usize + i].vseq = p.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == self.current) as isize;
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos as usize].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos as usize].tone = 0;
        }

        if hook_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }

        1
    }

    fn process_hook(&mut self, ev: ImeKeyEvent) -> i32 {
        if !self.options.viet_key || self.current < 0 || self.buffer[self.current as usize].v_offset < 0 {
            return self.process_append(ev);
        }

        let cur = self.current as usize;
        let v_end = self.current - self.buffer[cur].v_offset;
        if v_end < 0 {
            return self.process_append(ev);
        }
        let vs = self.buffer[v_end as usize].vseq;
        if vs == VowelSeq::vs_nil {
            return self.process_append(ev);
        }
        let v = VSEQ_LIST[vs as usize].v;

        if VSEQ_LIST[vs as usize].len > 1
            && ev.ev_type != ImeKeyEvName::Bowl
            && (v[0] == VnLexiName::vnl_u || v[0] == VnLexiName::vnl_uh)
            && (v[1] == VnLexiName::vnl_o || v[1] == VnLexiName::vnl_oh || v[1] == VnLexiName::vnl_or)
        {
            return self.process_hook_with_uo(ev);
        }

        let v_start = v_end - (VSEQ_LIST[vs as usize].len as isize - 1);
        let cur_tone_pos = v_start + self.get_tone_position(vs, v_end == self.current) as isize;
        if v_start < 0 || cur_tone_pos < 0 {
            return self.process_append(ev);
        }
        let tone = self.buffer[cur_tone_pos as usize].tone;

        let mut new_vs = VSEQ_LIST[vs as usize].with_hook;
        let mut hook_removed = false;

        if new_vs == VowelSeq::vs_nil {
            if VSEQ_LIST[vs as usize].hook_pos == -1 {
                return self.process_append(ev);
            }
            let change_pos = v_start + VSEQ_LIST[vs as usize].hook_pos as isize;
            let cur_ch = self.buffer[change_pos as usize].vn_sym;
            let new_ch = match cur_ch {
                VnLexiName::vnl_ab => VnLexiName::vnl_a,
                VnLexiName::vnl_uh => VnLexiName::vnl_u,
                _ => VnLexiName::vnl_o,
            };
            if !self.options.free_marking && change_pos != self.current {
                return self.process_append(ev);
            }
            match ev.ev_type {
                ImeKeyEvName::HookU if cur_ch != VnLexiName::vnl_uh => return self.process_append(ev),
                ImeKeyEvName::HookO if cur_ch != VnLexiName::vnl_oh => return self.process_append(ev),
                ImeKeyEvName::Bowl if cur_ch != VnLexiName::vnl_ab => return self.process_append(ev),
                ImeKeyEvName::HookUo if cur_ch == VnLexiName::vnl_ab => return self.process_append(ev),
                _ => {}
            }
            self.mark_change(change_pos);
            self.buffer[change_pos as usize].vn_sym = new_ch;

            new_vs = match VSEQ_LIST[vs as usize].len {
                3 => lookup_vseq(
                    self.buffer[v_start as usize].vn_sym,
                    self.buffer[v_start as usize + 1].vn_sym,
                    self.buffer[v_start as usize + 2].vn_sym,
                ),
                2 => lookup_vseq(
                    self.buffer[v_start as usize].vn_sym,
                    self.buffer[v_start as usize + 1].vn_sym,
                    VnLexiName::vnl_nonVnChar,
                ),
                _ => lookup_vseq(
                    self.buffer[v_start as usize].vn_sym,
                    VnLexiName::vnl_nonVnChar,
                    VnLexiName::vnl_nonVnChar,
                ),
            };
            hook_removed = true;
        } else {
            let info = &VSEQ_LIST[new_vs as usize];
            let hp = info.hook_pos as usize;
            match ev.ev_type {
                ImeKeyEvName::HookU if info.v[hp] != VnLexiName::vnl_uh => return self.process_append(ev),
                ImeKeyEvName::HookO if info.v[hp] != VnLexiName::vnl_oh => return self.process_append(ev),
                ImeKeyEvName::Bowl if info.v[hp] != VnLexiName::vnl_ab => return self.process_append(ev),
                ImeKeyEvName::HookUo if info.v[hp] == VnLexiName::vnl_ab => return self.process_append(ev),
                _ => {}
            }

            let c1 = if self.buffer[cur].c1_offset != -1 {
                self.buffer[(self.current - self.buffer[cur].c1_offset) as usize].cseq
            } else {
                ConSeq::cs_nil
            };
            let c2 = if self.buffer[cur].c2_offset != -1 {
                self.buffer[(self.current - self.buffer[cur].c2_offset) as usize].cseq
            } else {
                ConSeq::cs_nil
            };
            if !is_valid_cvc(c1, new_vs, c2) {
                return self.process_append(ev);
            }
            let change_pos = v_start + info.hook_pos as isize;
            if !self.options.free_marking && change_pos != self.current {
                return self.process_append(ev);
            }
            self.mark_change(change_pos);
            self.buffer[change_pos as usize].vn_sym = info.v[hp];
        }

        if new_vs == VowelSeq::vs_nil {
            return 1;
        }
        let info = &VSEQ_LIST[new_vs as usize];
        for i in 0..info.len {
            self.buffer[v_start as usize + i].vseq = info.sub[i];
        }

        let new_tone_pos = v_start + self.get_tone_position(new_vs, v_end == self.current) as isize;
        if cur_tone_pos != new_tone_pos && tone != 0 {
            self.mark_change(new_tone_pos);
            self.buffer[new_tone_pos as usize].tone = tone;
            self.mark_change(cur_tone_pos);
            self.buffer[cur_tone_pos as usize].tone = 0;
        }

        if hook_removed {
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
        }

        1
    }

    fn process_tone(&mut self, ev: ImeKeyEvent) -> i32 {
        if self.current < 0 || !self.options.viet_key {
            return self.process_append(ev);
        }

        let cur = self.current as usize;
        if self.buffer[cur].form == VnWordForm::C
            && (self.buffer[cur].cseq == ConSeq::cs_gi || self.buffer[cur].cseq == ConSeq::cs_gin)
        {
            let p = if self.buffer[cur].cseq == ConSeq::cs_gi {
                self.current
            } else {
                self.current - 1
            };
            if p < 0 {
                return self.process_append(ev);
            }
            if self.buffer[p as usize].tone == 0 && ev.tone == 0 {
                return self.process_append(ev);
            }
            self.mark_change(p);
            if self.buffer[p as usize].tone == ev.tone {
                self.buffer[p as usize].tone = 0;
                self.single_mode = false;
                self.process_append(ev);
                self.reverted = true;
                return 1;
            }
            self.buffer[p as usize].tone = ev.tone;
            return 1;
        }

        if self.buffer[cur].v_offset < 0 {
            return self.process_append(ev);
        }

        let v_end = self.current - self.buffer[cur].v_offset;
        if v_end < 0 {
            return self.process_append(ev);
        }
        let vs = self.buffer[v_end as usize].vseq;
        if vs == VowelSeq::vs_nil {
            return self.process_append(ev);
        }
        let info = &VSEQ_LIST[vs as usize];
        if self.options.spell_check_enabled && !self.options.free_marking && !info.complete {
            return self.process_append(ev);
        }

        if self.buffer[cur].form == VnWordForm::Vc || self.buffer[cur].form == VnWordForm::Cvc {
            let cs = self.buffer[cur].cseq;
            if matches!(cs, ConSeq::cs_c | ConSeq::cs_ch | ConSeq::cs_p | ConSeq::cs_t)
                && matches!(ev.tone, 2 | 3 | 4)
            {
                return self.process_append(ev);
            }
        }

        let tone_offset = self.get_tone_position(vs, v_end == self.current) as isize;
        let tone_pos = v_end - (info.len as isize - 1) + tone_offset;
        if tone_pos < 0 {
            return self.process_append(ev);
        }
        if self.buffer[tone_pos as usize].tone == 0 && ev.tone == 0 {
            return self.process_append(ev);
        }

        if self.buffer[tone_pos as usize].tone == ev.tone {
            self.mark_change(tone_pos);
            self.buffer[tone_pos as usize].tone = 0;
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
            return 1;
        }

        self.mark_change(tone_pos);
        self.buffer[tone_pos as usize].tone = ev.tone;
        1
    }

    fn process_dd(&mut self, ev: ImeKeyEvent) -> i32 {
        if !self.options.viet_key || self.current < 0 {
            return self.process_append(ev);
        }

        let cur = self.current as usize;
        if self.buffer[cur].form == VnWordForm::NonVn
            && self.buffer[cur].vn_sym == VnLexiName::vnl_d
            && self.current > 0
            && (self.buffer[cur - 1].vn_sym == VnLexiName::vnl_nonVnChar
                || !self.buffer[cur - 1].vn_sym.is_vowel())
        {
            self.single_mode = true;
            self.mark_change(self.current);
            self.buffer[cur].cseq = ConSeq::cs_dd;
            self.buffer[cur].vn_sym = VnLexiName::vnl_dd;
            self.buffer[cur].form = VnWordForm::C;
            self.buffer[cur].c1_offset = 0;
            self.buffer[cur].c2_offset = -1;
            self.buffer[cur].v_offset = -1;
            return 1;
        }

        if self.buffer[cur].c1_offset < 0 {
            return self.process_append(ev);
        }

        let pos = self.current - self.buffer[cur].c1_offset;
        if pos < 0 || (!self.options.free_marking && pos != self.current) {
            return self.process_append(ev);
        }

        let p = pos as usize;
        if self.buffer[p].cseq == ConSeq::cs_d {
            self.mark_change(pos);
            self.buffer[p].cseq = ConSeq::cs_dd;
            self.buffer[p].vn_sym = VnLexiName::vnl_dd;
            self.single_mode = true;
            return 1;
        }

        if self.buffer[p].cseq == ConSeq::cs_dd {
            self.mark_change(pos);
            self.buffer[p].cseq = ConSeq::cs_d;
            self.buffer[p].vn_sym = VnLexiName::vnl_d;
            self.single_mode = false;
            self.process_append(ev);
            self.reverted = true;
            return 1;
        }

        self.process_append(ev)
    }

    fn process_map_char(&mut self, mut ev: ImeKeyEvent) -> i32 {
        let ret = self.process_append(ev);
        if !self.options.viet_key {
            return ret;
        }

        if self.current >= 0
            && !matches!(
                self.buffer[self.current as usize].form,
                VnWordForm::Empty | VnWordForm::NonVn
            )
        {
            return 1;
        }

        if self.current < 0 {
            return 0;
        }

        self.current -= 1;
        let mut undo = false;

        if self.current >= 0 {
            let entry = self.buffer[self.current as usize];
            if !matches!(entry.form, VnWordForm::Empty | VnWordForm::NonVn) {
                let mut prev_sym = entry.vn_sym;
                if entry.caps {
                    prev_sym = prev_sym.change_case();
                }
                if prev_sym == ev.vn_sym {
                    if entry.form != VnWordForm::C {
                        if entry.v_offset >= 0 {
                            let v_end = self.current - entry.v_offset;
                            let vs = if v_end >= 0 {
                                self.buffer[v_end as usize].vseq
                            } else {
                                VowelSeq::vs_nil
                            };
                            if vs != VowelSeq::vs_nil {
                                let v_start = v_end - VSEQ_LIST[vs as usize].len as isize + 1;
                                let cur_tone_pos = v_start
                                    + self.get_tone_position(vs, v_end == self.current) as isize;
                                if v_start >= 0 && cur_tone_pos >= 0 {
                                    let tone = self.buffer[cur_tone_pos as usize].tone;
                                    self.mark_change(self.current);
                                    self.current -= 1;

                                    if tone != 0
                                        && self.current >= 0
                                        && matches!(
                                            self.buffer[self.current as usize].form,
                                            VnWordForm::V | VnWordForm::Cv
                                        )
                                    {
                                        let new_vs = self.buffer[self.current as usize].vseq;
                                        if new_vs != VowelSeq::vs_nil {
                                            let new_tone_pos = v_start
                                                + self.get_tone_position(new_vs, true) as isize;
                                            if new_tone_pos >= 0 && new_tone_pos != cur_tone_pos {
                                                self.mark_change(new_tone_pos);
                                                self.buffer[new_tone_pos as usize].tone = tone;
                                                self.mark_change(cur_tone_pos);
                                                self.buffer[cur_tone_pos as usize].tone = 0;
                                            }
                                        }
                                    }
                                    undo = true;
                                }
                            }
                        }
                    } else {
                        self.mark_change(self.current);
                        self.current -= 1;
                        undo = true;
                    }
                }
            }
        }

        ev.ev_type = ImeKeyEvName::Normal;
        ev.ch_type = char_type(ev.key_code);
        ev.vn_sym = ascii_to_vn_lexi(ev.key_code);
        let ret = self.process_append(ev);
        if undo {
            self.single_mode = false;
            self.reverted = true;
            return 1;
        }
        ret
    }

    fn process_telex_w(&mut self, mut ev: ImeKeyEvent) -> i32 {
        if !self.options.viet_key {
            return self.process_append(ev);
        }

        if self.used_as_map_char {
            let sym = if ev.key_code.is_uppercase() {
                VnLexiName::vnl_Uh
            } else {
                VnLexiName::vnl_uh
            };
            ev.ev_type = ImeKeyEvName::MapChar(sym);
            ev.vn_sym = sym;
            ev.ch_type = ImeCharType::Vn;
            let ret = self.process_map_char(ev);
            if ret == 0 {
                if self.current >= 0 {
                    self.current -= 1;
                }
                self.used_as_map_char = false;
                ev.ev_type = ImeKeyEvName::HookAll;
                return self.process_hook(ev);
            }
            return ret;
        }

        ev.ev_type = ImeKeyEvName::HookAll;
        self.used_as_map_char = false;
        let ret = self.process_hook(ev);
        if ret == 0 {
            if self.current >= 0 {
                self.current -= 1;
            }
            let sym = if ev.key_code.is_uppercase() {
                VnLexiName::vnl_Uh
            } else {
                VnLexiName::vnl_uh
            };
            ev.ev_type = ImeKeyEvName::MapChar(sym);
            ev.vn_sym = sym;
            ev.ch_type = ImeCharType::Vn;
            self.used_as_map_char = true;
            return self.process_map_char(ev);
        }
        ret
    }

    fn process_append(&mut self, ev: ImeKeyEvent) -> i32 {
        match ev.ch_type {
            ImeCharType::Reset => {
                self.reset();
                0
            }
            ImeCharType::WordBreak => {
                self.single_mode = false;
                self.process_word_end(ev)
            }
            ImeCharType::NonVn => {
                self.current += 1;
                let cur = self.current as usize;
                let lower = ev.vn_sym.to_lower();
                self.buffer[cur] = WordInfo {
                    form: VnWordForm::NonVn,
                    c1_offset: -1,
                    c2_offset: -1,
                    v_offset: -1,
                    key_code: ev.key_code,
                    vn_sym: lower,
                    tone: 0,
                    caps: lower != ev.vn_sym,
                    ..Default::default()
                };
                0
            }
            ImeCharType::Vn => {
                let sym = match ev.ev_type {
                    ImeKeyEvName::MapChar(s) => s,
                    _ => ev.vn_sym,
                };
                let mut ev2 = ev;
                ev2.vn_sym = sym;
                if sym.is_vowel() {
                    let v = sym.to_lower().no_tone();
                    if self.current >= 0 {
                        let prev = self.buffer[self.current as usize];
                        if prev.form == VnWordForm::C
                            && ((prev.cseq == ConSeq::cs_q && v == VnLexiName::vnl_u)
                                || (prev.cseq == ConSeq::cs_g && v == VnLexiName::vnl_i))
                        {
                            return self.append_consonant(ev2);
                        }
                    }
                    self.append_vowel(ev2)
                } else {
                    self.append_consonant(ev2)
                }
            }
        }
    }

    fn append_vowel(&mut self, ev: ImeKeyEvent) -> i32 {
        self.current += 1;
        let cur = self.current as usize;
        let lower_sym = ev.vn_sym.to_lower();
        let can_sym = lower_sym.no_tone();

        self.buffer[cur] = WordInfo {
            vn_sym: can_sym,
            caps: lower_sym != ev.vn_sym,
            tone: lower_sym.tone_of(),
            key_code: ev.key_code,
            ..Default::default()
        };

        if self.current == 0 || !self.options.viet_key {
            self.buffer[cur].form = VnWordForm::V;
            self.buffer[cur].v_offset = 0;
            self.buffer[cur].vseq =
                lookup_vseq(can_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
            if !self.options.viet_key || ev.key_code.is_ascii_alphabetic() {
                return 0;
            }
            self.mark_change(self.current);
            return 1;
        }

        let prev = self.buffer[cur - 1];
        match prev.form {
            VnWordForm::Empty => {
                self.buffer[cur].form = VnWordForm::V;
                self.buffer[cur].v_offset = 0;
                self.buffer[cur].vseq =
                    lookup_vseq(can_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
            }
            VnWordForm::NonVn | VnWordForm::Cvc | VnWordForm::Vc => {
                self.buffer[cur].form = VnWordForm::NonVn;
            }
            VnWordForm::V | VnWordForm::Cv => {
                let vs = prev.vseq;
                let prev_tone_pos =
                    (self.current - 1) - (VSEQ_LIST[vs as usize].len as isize - 1)
                        + self.get_tone_position(vs, true) as isize;
                let mut tone = self.buffer[prev_tone_pos as usize].tone;

                let mut new_vs = if lower_sym != can_sym && tone != 0 {
                    VowelSeq::vs_nil
                } else {
                    match VSEQ_LIST[vs as usize].len {
                        3 => VowelSeq::vs_nil,
                        2 => lookup_vseq(
                            VSEQ_LIST[vs as usize].v[0],
                            VSEQ_LIST[vs as usize].v[1],
                            can_sym,
                        ),
                        _ => lookup_vseq(
                            VSEQ_LIST[vs as usize].v[0],
                            can_sym,
                            VnLexiName::vnl_nonVnChar,
                        ),
                    }
                };

                if new_vs != VowelSeq::vs_nil && prev.form == VnWordForm::Cv {
                    let cs = self.buffer[(self.current - 1 - prev.c1_offset) as usize].cseq;
                    if !is_valid_cv(cs, new_vs) {
                        new_vs = VowelSeq::vs_nil;
                    }
                }

                if new_vs == VowelSeq::vs_nil {
                    self.buffer[cur].form = VnWordForm::NonVn;
                } else {
                    self.buffer[cur].form = prev.form;
                    self.buffer[cur].c1_offset = if prev.form == VnWordForm::Cv {
                        prev.c1_offset + 1
                    } else {
                        -1
                    };
                    self.buffer[cur].c2_offset = -1;
                    self.buffer[cur].v_offset = 0;
                    self.buffer[cur].vseq = new_vs;
                    self.buffer[cur].tone = 0;

                    let new_tone = lower_sym.tone_of();
                    if tone == 0 {
                        if new_tone != 0 {
                            let tone_pos = self.get_tone_position(new_vs, true) as isize
                                + ((self.current - 1) - VSEQ_LIST[vs as usize].len as isize + 1);
                            self.mark_change(tone_pos);
                            self.buffer[tone_pos as usize].tone = new_tone;
                            return 1;
                        }
                    } else {
                        let new_tone_pos = self.get_tone_position(new_vs, true) as isize
                            + ((self.current - 1) - VSEQ_LIST[vs as usize].len as isize + 1);
                        if new_tone_pos != prev_tone_pos {
                            self.mark_change(prev_tone_pos);
                            self.buffer[prev_tone_pos as usize].tone = 0;
                            self.mark_change(new_tone_pos);
                            if new_tone != 0 {
                                tone = new_tone;
                            }
                            self.buffer[new_tone_pos as usize].tone = tone;
                            return 1;
                        }
                        if new_tone != 0 && new_tone != tone {
                            self.mark_change(prev_tone_pos);
                            self.buffer[prev_tone_pos as usize].tone = new_tone;
                            return 1;
                        }
                    }
                }
            }
            VnWordForm::C => {
                let new_vs =
                    lookup_vseq(can_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
                let cs = prev.cseq;
                if !is_valid_cv(cs, new_vs) {
                    self.buffer[cur].form = VnWordForm::NonVn;
                } else {
                    self.buffer[cur].form = VnWordForm::Cv;
                    self.buffer[cur].c1_offset = 1;
                    self.buffer[cur].c2_offset = -1;
                    self.buffer[cur].v_offset = 0;
                    self.buffer[cur].vseq = new_vs;

                    if cs == ConSeq::cs_gi && prev.tone != 0 {
                        if self.buffer[cur].tone == 0 {
                            self.buffer[cur].tone = prev.tone;
                        }
                        self.mark_change(self.current - 1);
                        self.buffer[cur - 1].tone = 0;
                        return 1;
                    }
                }
            }
        }

        if ev.key_code.is_ascii_alphabetic() {
            return 0;
        }
        self.mark_change(self.current);
        1
    }

    fn append_consonant(&mut self, ev: ImeKeyEvent) -> i32 {
        let mut complex_event = false;
        self.current += 1;
        let cur = self.current as usize;
        let lower_sym = ev.vn_sym.to_lower();

        self.buffer[cur] = WordInfo {
            vn_sym: lower_sym,
            caps: lower_sym != ev.vn_sym,
            key_code: ev.key_code,
            tone: 0,
            ..Default::default()
        };

        if self.current == 0 || !self.options.viet_key {
            self.buffer[cur].form = VnWordForm::C;
            self.buffer[cur].c1_offset = 0;
            self.buffer[cur].cseq =
                lookup_cseq(lower_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
            return 0;
        }

        let prev = self.buffer[cur - 1];
        match prev.form {
            VnWordForm::NonVn => {
                self.buffer[cur].form = VnWordForm::NonVn;
                return 0;
            }
            VnWordForm::Empty => {
                self.buffer[cur].form = VnWordForm::C;
                self.buffer[cur].c1_offset = 0;
                self.buffer[cur].cseq =
                    lookup_cseq(lower_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
                return 0;
            }
            VnWordForm::V | VnWordForm::Cv => {
                let vs = prev.vseq;
                let new_vs = if vs == VowelSeq::vs_uoh || vs == VowelSeq::vs_uho {
                    VowelSeq::vs_uhoh
                } else {
                    vs
                };
                let c1 = if prev.c1_offset != -1 {
                    self.buffer[(self.current - 1 - prev.c1_offset) as usize].cseq
                } else {
                    ConSeq::cs_nil
                };
                let new_cs =
                    lookup_cseq(lower_sym, VnLexiName::vnl_nonVnChar, VnLexiName::vnl_nonVnChar);
                if is_valid_cvc(c1, new_vs, new_cs) {
                    if vs == VowelSeq::vs_uho {
                        self.mark_change(self.current - 1);
                        self.buffer[cur - 1].vn_sym = VnLexiName::vnl_oh;
                        self.buffer[cur - 1].vseq = VowelSeq::vs_uhoh;
                        complex_event = true;
                    } else if vs == VowelSeq::vs_uoh {
                        self.mark_change(self.current - 2);
                        self.buffer[cur - 2].vn_sym = VnLexiName::vnl_uh;
                        self.buffer[cur - 2].vseq = VowelSeq::vs_uh;
                        self.buffer[cur - 1].vseq = VowelSeq::vs_uhoh;
                        complex_event = true;
                    }

                    if prev.form == VnWordForm::V {
                        self.buffer[cur].form = VnWordForm::Vc;
                        self.buffer[cur].c1_offset = -1;
                    } else {
                        self.buffer[cur].form = VnWordForm::Cvc;
                        self.buffer[cur].c1_offset = prev.c1_offset + 1;
                    }
                    self.buffer[cur].c2_offset = 0;
                    self.buffer[cur].v_offset = 1;
                    self.buffer[cur].cseq = new_cs;

                    let old_idx = (self.current - 1) - (VSEQ_LIST[vs as usize].len as isize - 1)
                        + self.get_tone_position(vs, true) as isize;
                    let old_tone = self.buffer[old_idx as usize].tone;
                    if old_tone != 0 {
                        let new_idx = (self.current - 1)
                            - (VSEQ_LIST[new_vs as usize].len as isize - 1)
                            + self.get_tone_position(new_vs, false) as isize;
                        if new_idx != old_idx {
                            self.mark_change(new_idx);
                            self.buffer[new_idx as usize].tone = old_tone;
                            self.mark_change(old_idx);
                            self.buffer[old_idx as usize].tone = 0;
                            return 1;
                        }
                    }
                } else {
                    self.buffer[cur].form = VnWordForm::NonVn;
                }
                if complex_event {
                    return 1;
                }
                return 0;
            }
            VnWordForm::C | VnWordForm::Vc | VnWordForm::Cvc => {
                let cs = prev.cseq;
                let mut new_cs = if cs == ConSeq::cs_nil {
                    ConSeq::cs_nil
                } else {
                    match CSEQ_LIST[cs as usize].len {
                        3 => ConSeq::cs_nil,
                        2 => lookup_cseq(
                            CSEQ_LIST[cs as usize].c[0],
                            CSEQ_LIST[cs as usize].c[1],
                            lower_sym,
                        ),
                        _ => lookup_cseq(
                            CSEQ_LIST[cs as usize].c[0],
                            lower_sym,
                            VnLexiName::vnl_nonVnChar,
                        ),
                    }
                };

                if new_cs != ConSeq::cs_nil
                    && (prev.form == VnWordForm::Vc || prev.form == VnWordForm::Cvc)
                {
                    let c1 = if prev.c1_offset != -1 {
                        self.buffer[(self.current - 1 - prev.c1_offset) as usize].cseq
                    } else {
                        ConSeq::cs_nil
                    };
                    let v_idx = (self.current - 1) - prev.v_offset;
                    let vs = self.buffer[v_idx as usize].vseq;
                    if !is_valid_cvc(c1, vs, new_cs) {
                        new_cs = ConSeq::cs_nil;
                    }
                }

                if new_cs == ConSeq::cs_nil {
                    self.buffer[cur].form = VnWordForm::NonVn;
                } else {
                    match prev.form {
                        VnWordForm::C => {
                            self.buffer[cur].form = VnWordForm::C;
                            self.buffer[cur].c1_offset = 0;
                            self.buffer[cur].c2_offset = -1;
                            self.buffer[cur].v_offset = -1;
                        }
                        VnWordForm::Vc => {
                            self.buffer[cur].form = VnWordForm::Vc;
                            self.buffer[cur].c1_offset = -1;
                            self.buffer[cur].c2_offset = 0;
                            self.buffer[cur].v_offset = prev.v_offset + 1;
                        }
                        _ => {
                            self.buffer[cur].form = VnWordForm::Cvc;
                            self.buffer[cur].c1_offset = prev.c1_offset + 1;
                            self.buffer[cur].c2_offset = 0;
                            self.buffer[cur].v_offset = prev.v_offset + 1;
                        }
                    }
                    self.buffer[cur].cseq = new_cs;
                }
                return 0;
            }
        }
    }

    fn process_word_end(&mut self, ev: ImeKeyEvent) -> i32 {
        if !self.options.spell_check_enabled
            || self.single_mode
            || self.current < 0
            || self.key_restoring
        {
            self.current += 1;
            let cur = self.current as usize;
            let lower = ev.vn_sym.to_lower();
            self.buffer[cur] = WordInfo {
                form: VnWordForm::Empty,
                key_code: ev.key_code,
                vn_sym: lower,
                caps: lower != ev.vn_sym,
                ..Default::default()
            };
            return 0;
        }

        if self.options.auto_non_vn_restore && self.last_word_is_non_vn() {
            if self.restore_key_strokes() != 0 {
                self.key_restored = true;
                self.output_written = true;
            }
        }

        self.current += 1;
        let cur = self.current as usize;
        let lower = ev.vn_sym.to_lower();
        self.buffer[cur] = WordInfo {
            form: VnWordForm::Empty,
            key_code: ev.key_code,
            vn_sym: lower,
            caps: lower != ev.vn_sym,
            ..Default::default()
        };

        if self.key_restored {
            self.out_buf.push(ev.key_code);
            return 1;
        }
        0
    }

    fn restore_key_strokes(&mut self) -> i32 {
        if !self.last_word_has_vn_mark() {
            return 0;
        }

        self.backs = 0;
        self.change_pos = self.current + 1;

        let mut key_start = self.key_current;
        let mut converted = false;
        while key_start >= 0
            && self.key_strokes[key_start as usize].ev.ch_type != ImeCharType::WordBreak
        {
            if self.key_strokes[key_start as usize].converted {
                converted = true;
            }
            key_start -= 1;
        }
        key_start += 1;

        if !converted {
            return 0;
        }

        while self.current >= 0 && self.buffer[self.current as usize].form != VnWordForm::Empty {
            self.current -= 1;
        }
        self.mark_change(self.current + 1);

        self.key_restoring = true;
        for i in key_start..=self.key_current {
            if (self.current + 1) as usize >= MAX_IME_BUFFER {
                break;
            }
            let key_code = self.key_strokes[i as usize].ev.key_code;
            self.out_buf.push(key_code);
            let sym_ev = key_to_symbol_event(key_code);
            self.key_strokes[i as usize].converted = false;
            self.process_append(sym_ev);
        }
        self.key_restoring = false;
        1
    }

    fn last_word_is_non_vn(&self) -> bool {
        if self.current < 0 {
            return false;
        }
        let cur = self.current as usize;
        match self.buffer[cur].form {
            VnWordForm::NonVn => true,
            VnWordForm::Empty | VnWordForm::C => false,
            VnWordForm::V | VnWordForm::Cv => {
                let vs = self.buffer[cur].vseq;
                vs == VowelSeq::vs_nil || !VSEQ_LIST[vs as usize].complete
            }
            VnWordForm::Vc | VnWordForm::Cvc => {
                let v_idx = self.current - self.buffer[cur].v_offset;
                if v_idx < 0 {
                    return true;
                }
                let vs = self.buffer[v_idx as usize].vseq;
                if vs == VowelSeq::vs_nil || !VSEQ_LIST[vs as usize].complete {
                    return true;
                }
                let cs = self.buffer[cur].cseq;
                let c1 = if self.buffer[cur].c1_offset != -1 && self.current >= self.buffer[cur].c1_offset {
                    self.buffer[(self.current - self.buffer[cur].c1_offset) as usize].cseq
                } else {
                    ConSeq::cs_nil
                };
                if !is_valid_cvc(c1, vs, cs) {
                    return true;
                }
                let tone_pos =
                    (v_idx - VSEQ_LIST[vs as usize].len as isize + 1)
                        + self.get_tone_position(vs, false) as isize;
                if tone_pos < 0 {
                    return true;
                }
                let tone = self.buffer[tone_pos as usize].tone;
                if matches!(cs, ConSeq::cs_c | ConSeq::cs_ch | ConSeq::cs_p | ConSeq::cs_t)
                    && matches!(tone, 2 | 3 | 4)
                {
                    return true;
                }
                false
            }
        }
    }

    fn last_word_has_vn_mark(&self) -> bool {
        let mut i = self.current;
        while i >= 0 && self.buffer[i as usize].form != VnWordForm::Empty {
            let sym = self.buffer[i as usize].vn_sym;
            if sym != VnLexiName::vnl_nonVnChar {
                if sym.is_vowel() && self.buffer[i as usize].tone != 0 {
                    return true;
                }
                if sym != sym.root_char() {
                    return true;
                }
            }
            i -= 1;
        }
        false
    }
}
