// hoyukey-core: VNI transform

use crate::config::InputMethod;
use crate::engine::transform_word_for_method;

pub fn transform_vni(
    word: &str,
    ch: char,
    modern_tone: bool,
    free_marking: bool,
    smart_english: bool,
    _modify_tone_in_word: bool,
) -> Option<String> {
    transform_word_for_method(
        word,
        ch,
        InputMethod::Vni,
        modern_tone,
        free_marking,
        smart_english,
        false,
    )
}
