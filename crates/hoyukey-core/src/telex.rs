// hoyukey-core: Telex transform

use crate::config::InputMethod;
use crate::engine::transform_word_for_method;

#[allow(clippy::too_many_arguments)]
pub fn transform_telex(
    word: &str,
    ch: char,
    modern_tone: bool,
    free_marking: bool,
    smart_english: bool,
    simple_telex: bool,
    _modify_tone_in_word: bool,
    _raw_keys: Option<&str>,
) -> Option<String> {
    transform_word_for_method(
        word,
        ch,
        InputMethod::Telex,
        modern_tone,
        free_marking,
        smart_english,
        simple_telex,
    )
}
