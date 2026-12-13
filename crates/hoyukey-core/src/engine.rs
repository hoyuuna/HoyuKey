// hoyukey-core: Vietnamese Typing Engine

use crate::config::{InputMethod, TypingConfig};
use crate::ime::{ImeEngine, ImeInputMethod};
use crate::phonotactics::is_valid_vietnamese_phonotactics;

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

pub(crate) fn transform_word_for_method(
    word: &str,
    ch: char,
    input_method: InputMethod,
    modern_tone: bool,
    free_marking: bool,
    smart_english: bool,
    simple_telex: bool,
) -> Option<String> {
    let mut uk = ImeEngine::new();
    uk.options.input_method = match input_method {
        InputMethod::Vni => ImeInputMethod::Vni,
        InputMethod::Telex => {
            if simple_telex {
                ImeInputMethod::SimpleTelex
            } else {
                ImeInputMethod::Telex
            }
        }
    };
    uk.options.modern_style = modern_tone;
    uk.options.free_marking = free_marking;
    uk.options.spell_check_enabled = smart_english;
    uk.options.auto_non_vn_restore = false;

    for c in word.chars() {
        uk.process_char(c);
    }
    let out = uk.process_char(ch);
    if out.modified {
        Some(uk.current_word_string())
    } else {
        None
    }
}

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
    uk: ImeEngine,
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
            uk: ImeEngine::new(),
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
        self.uk.reset();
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

    fn sync_uk_options(&mut self, config: &TypingConfig) {
        self.uk.options.viet_key = config.enabled;
        self.uk.options.input_method = match config.input_method {
            InputMethod::Vni => ImeInputMethod::Vni,
            InputMethod::Telex => {
                if config.simple_telex {
                    ImeInputMethod::SimpleTelex
                } else {
                    ImeInputMethod::Telex
                }
            }
        };
        self.uk.options.charset = config.charset;
        self.uk.options.free_marking = config.free_marking;
        self.uk.options.modern_style = config.modern_tone;
        self.uk.options.spell_check_enabled = config.smart_english;
        self.uk.options.auto_non_vn_restore = config.auto_restore;
    }

    fn sync_fields_from_uk(&mut self) {
        self.current_word = self.uk.current_word_string();
        self.raw_keys = self.uk.raw_word_string();
        self.has_transformed =
            self.current_word != self.raw_keys || has_vietnamese_diacritic(&self.current_word);
    }

    pub fn handle_backspace(&mut self, _simple_telex: bool) -> KeyAction {
        if !self.current_word.is_empty() {
            let out = self.uk.process_backspace();
            self.sync_fields_from_uk();
            if !self.history.is_empty() {
                self.history.pop();
            }
            if self.current_word.is_empty() {
                self.has_transformed = false;
                self.raw_keys.clear();
                self.history.clear();
            }
            if out.modified {
                return KeyAction::Transform {
                    backspaces: out.backs,
                    text: out.text,
                };
            }
        } else if let Some(last) = self.line_words.last_mut() {
            if last.spaces_after > 1 {
                last.spaces_after -= 1;
                self.uk.process_backspace();
            } else {
                let prev = self.line_words.pop().unwrap();
                self.current_word = prev.word;
                self.raw_keys = prev.raw;
                self.has_transformed = prev.transformed;
                self.was_at_line_start = prev.was_line_start;
                self.was_at_sentence_start = prev.was_sentence_start;
                self.uk.process_backspace();
            }
        } else if self.spaces_after_word > 0 {
            self.spaces_after_word -= 1;
            self.uk.process_backspace();
            if self.spaces_after_word == 0 {
                if let Some((word, raw, trans)) = self.last_word_before_space.take() {
                    self.current_word = word;
                    self.raw_keys = raw;
                    self.has_transformed = trans;
                }
            }
        }
        KeyAction::PassThrough
    }

    pub fn process_char(&mut self, mut ch: char, config: &TypingConfig) -> KeyAction {
        if !config.enabled {
            self.current_word.push(ch);
            self.raw_keys.push(ch);
            self.last_char_typed = Some(ch);
            return KeyAction::PassThrough;
        }

        self.sync_uk_options(config);

        let is_telex_bracket = !config.simple_telex
            && config.input_method == InputMethod::Telex
            && matches!(ch, '[' | ']' | '{' | '}');

        // 1. Phân tách ranh giới từ (khoảng trắng, dấu câu)
        if !is_telex_bracket && is_word_boundary(ch) {
            let was_space = ch == ' ';
            if was_space {
                self.spaces_after_word += 1;
                self.has_space_before = true;
            } else {
                self.has_space_before = false;
                self.spaces_after_word = 0;
            }

            let macro_match = if config.macro_enabled && !self.current_word.is_empty() {
                config
                    .macros
                    .iter()
                    .find(|m| {
                        m.enabled
                            && !m.key.is_empty()
                            && (m.key == self.current_word || m.key == self.raw_keys)
                    })
                    .map(|m| (self.current_word.chars().count(), format!("{}{}", m.value, ch)))
            } else {
                None
            };

            let out = if macro_match.is_some() {
                self.uk.reset();
                crate::ime::ImeOutput {
                    backs: 0,
                    text: String::new(),
                    modified: false,
                }
            } else {
                self.uk.process_char(ch)
            };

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

            if let Some((backspaces, text)) = macro_match {
                return KeyAction::Transform { backspaces, text };
            }
            if out.modified {
                return KeyAction::Transform {
                    backspaces: out.backs,
                    text: out.text,
                };
            }
            return KeyAction::PassThrough;
        }

        // 2. Tự động viết hoa đầu dòng / sau dấu chấm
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

        let out = self.uk.process_char(ch);
        self.sync_fields_from_uk();

        self.history.push(EngineStep {
            display_word: self.current_word.clone(),
            raw_keys: self.raw_keys.clone(),
            has_transformed: self.has_transformed,
        });

        if out.modified {
            KeyAction::Transform {
                backspaces: out.backs,
                text: out.text,
            }
        } else if did_auto_caps {
            KeyAction::Transform {
                backspaces: 0,
                text: ch.to_string(),
            }
        } else {
            KeyAction::PassThrough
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
    fn test_unikey_telex_core() {
        let config = TypingConfig::default();

        let mut e = Engine::new();
        assert_eq!(type_word(&mut e, "aw", &config), "ă");

        e.reset();
        assert_eq!(type_word(&mut e, "uwow", &config), "ươ");

        e.reset();
        assert_eq!(type_word(&mut e, "chuaarn", &config), "chuẩn");

        e.reset();
        assert_eq!(type_word(&mut e, "ddafi", &config), "đài");

        e.reset();
        assert_eq!(type_word(&mut e, "VIEETJ", &config), "VIỆT");

        e.reset();
        assert_eq!(type_word(&mut e, "choas", &config), "choá");
    }

    #[test]
    fn test_unikey_haru_urara() {
        let config = TypingConfig::default();
        let mut e = Engine::new();
        type_word(&mut e, "haru", &config);
        e.process_char(' ', &config);
        type_word(&mut e, "urara", &config);
        let action = e.process_char(' ', &config);
        match action {
            KeyAction::Transform { text, .. } => assert_eq!(text, "urara "),
            other => panic!("expected urara restore, got {other:?}"),
        }
    }

    #[test]
    fn test_unikey_vni_core() {
        let mut config = TypingConfig::default();
        config.input_method = InputMethod::Vni;

        let mut e = Engine::new();
        assert_eq!(type_word(&mut e, "tie6ng1", &config), "tiếng");

        e.reset();
        assert_eq!(type_word(&mut e, "d9uo7ng2", &config), "đường");
    }

    #[test]
    fn test_no_panic_on_space_vowel_backspace_and_z_consonant() {
        let config = TypingConfig::default();
        let mut e = Engine::new();
        // Trước đây: " a" + Backspace panic vì cur-1 là Empty (vs_nil)
        e.process_char(' ', &config);
        e.process_char('a', &config);
        e.handle_backspace(false);
        assert_eq!(e.current_word, "");

        // Trước đây: "zz" / "zn" panic vì 'z' có cseq = cs_nil
        e.reset();
        type_word(&mut e, "zz", &config);
        type_word(&mut e, "zn", &config);
    }

    #[test]
    fn test_no_panic_on_map_char_brackets_and_ascii_sweep() {
        let config = TypingConfig::default();
        let mut e = Engine::new();

        // Trước đây: gõ '[', ']', '{', '}' ở buffer rỗng gây panic tại ime.rs:1140 (index = -1)
        assert_eq!(type_word(&mut e, "[", &config), "ơ");
        e.reset();
        assert_eq!(type_word(&mut e, "]", &config), "ư");
        e.reset();
        assert_eq!(type_word(&mut e, "{", &config), "Ơ");
        e.reset();
        assert_eq!(type_word(&mut e, "}", &config), "Ư");

        // Double-tap undo và sau nguyên âm
        e.reset();
        e.process_char('[', &config);
        assert_eq!(
            e.process_char('[', &config),
            KeyAction::Transform {
                backspaces: 1,
                text: "[".to_string()
            }
        );
        e.reset();
        e.process_char(']', &config);
        assert_eq!(
            e.process_char(']', &config),
            KeyAction::Transform {
                backspaces: 1,
                text: "]".to_string()
            }
        );
        e.reset();
        e.process_char('a', &config);
        assert_eq!(e.process_char('[', &config), KeyAction::PassThrough);

        // Quét toàn bộ ASCII in được ở cả 3 chế độ + cặp 2 ký tự + Backspace
        for (method, simple_telex) in [
            (InputMethod::Telex, false),
            (InputMethod::Telex, true),
            (InputMethod::Vni, false),
        ] {
            let mut cfg = TypingConfig::default();
            cfg.input_method = method;
            cfg.simple_telex = simple_telex;
            for c1 in ' '..='~' {
                e.reset();
                e.process_char(c1, &cfg);
                e.handle_backspace(false);

                for c2 in [' ', 'a', 'd', 'e', 'o', 'u', 'w', '[', ']', '1', '6', '7', '8', '9'] {
                    e.reset();
                    e.process_char(c1, &cfg);
                    e.process_char(c2, &cfg);
                    e.handle_backspace(false);
                }
            }
        }
    }
}
