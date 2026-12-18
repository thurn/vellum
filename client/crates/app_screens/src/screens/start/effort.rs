//! The AI's effort slider's scale and the seed text's meaning.

use kit_ui::element::Action;

use super::{LEAST_EFFORT, Message, WORK_PER_LEVEL};

/// The engine steps a decision the opponent searches at effort `level`.
#[must_use]
pub fn work(level: u8) -> u64 {
    u64::from(level.clamp(LEAST_EFFORT, 100)) * WORK_PER_LEVEL
}

/// The effort slider's label for `level`: its work in millions of engine steps, as `30M`.
#[must_use]
pub fn effort_label(level: u8) -> String {
    format!("{}M", work(level) / 1_000_000)
}

/// The level the effort slider shows, if `action` is its press.
#[must_use]
pub fn effort_level(action: &Action) -> Option<u8> {
    match action.downcast_ref::<Message>()? {
        Message::Effort(level) => Some(*level),
        _ => None,
    }
}

/// Seed text that is neither blank nor a seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotASeed;

/// The seed the text `words` asks for: `Ok(None)` while it is blank, which deals
/// from the clock, and an error unless it is a whole number from 0 to 2^32 - 1.
///
/// # Errors
///
/// When `words` is neither blank nor such a number.
pub fn seed(words: &str) -> Result<Option<u32>, NotASeed> {
    let words = words.trim();
    if words.is_empty() {
        return Ok(None);
    }
    words.parse().map(Some).map_err(|_| NotASeed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::start::DEFAULT_EFFORT;

    #[test]
    fn the_default_effort_is_30m_and_the_slider_runs_from_2m_to_40m() {
        assert_eq!(work(DEFAULT_EFFORT), 30_000_000);
        assert_eq!(effort_label(DEFAULT_EFFORT), "30M");
        assert_eq!(effort_label(0), "2M");
        assert_eq!(effort_label(100), "40M");
    }
}
