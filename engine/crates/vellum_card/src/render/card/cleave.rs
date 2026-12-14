//! A cleave spell's one paragraph for its two texts: the text with its bracketed words, as
//! Oracle prints it.

use super::Ctx;
use crate::ability::AbilityKind;
use crate::cost::{CastingOption, RewritingKeyword};
use crate::definition::Face;

/// The paragraph `text` of the face's ability at `index`, with the words its cleaved text
/// removes in square brackets, when the face has cleave and that ability is the spell's
/// uncleaved text: "Destroy target [attacking] creature." ([CR 702.148a]): "If this spell’s
/// cleave cost was paid, change its text by removing all text found within square brackets
/// in the spell’s rules text." The face lists both texts, and the bracketed words are what
/// the longer adds to the shorter. Only one bracketed span is supported: texts that differ
/// otherwise print the longer text unchanged, so `card-text` fails rather than showing a
/// guess.
///
/// [CR 702.148a]: https://yawgatog.com/resources/magic-rules/#R702148a
pub(super) fn bracketed(ctx: &mut Ctx, face: &Face, index: usize, text: String) -> String {
    let Some(cleaved) = face.casting.iter().find_map(|option| {
        if let CastingOption::Rewritten {
            keyword: RewritingKeyword::Cleave,
            ability,
            ..
        } = *option
            && ability.index() != index
        {
            face.abilities.get(ability.index())
        } else {
            None
        }
    }) else {
        return text;
    };
    if face.abilities[index].kind() != AbilityKind::Spell {
        return text;
    }
    let shorter = ctx.paragraph(cleaved);
    with_brackets(&text, &shorter).unwrap_or(text)
}

/// `longer` with the one span of whole words it adds to `shorter` in square brackets, or
/// `None` if `longer` is not `shorter` with one such span inserted.
fn with_brackets(longer: &str, shorter: &str) -> Option<String> {
    let extra = longer.len().checked_sub(shorter.len())?;
    if extra == 0 {
        return None;
    }
    // Each place the span could start, from the last: the span is `longer[start..start +
    // extra]`, and removing it must leave `shorter`.
    (0..=shorter.len())
        .rev()
        .filter(|&start| longer.is_char_boundary(start) && longer.is_char_boundary(start + extra))
        .find_map(|start| {
            let (before, rest) = longer.split_at(start);
            let (span, after) = rest.split_at(extra);
            if !shorter.starts_with(before) || !shorter.ends_with(after) {
                return None;
            }
            // The brackets hold words: any space at either end of the span stays outside.
            let lead = span.len() - span.trim_start().len();
            let trail = span.len() - span.trim_end().len();
            let words = span.trim();
            let starts_word =
                lead > 0 || before.is_empty() || before.ends_with(char::is_whitespace);
            let ends_word = after.is_empty()
                || trail > 0
                || after.starts_with(|c: char| c.is_whitespace() || c.is_ascii_punctuation());
            (!words.is_empty() && starts_word && ends_word).then(|| {
                format!(
                    "{before}{}[{words}]{}{after}",
                    &span[..lead],
                    &span[span.len() - trail..]
                )
            })
        })
}

#[cfg(test)]
mod tests {
    use super::with_brackets;

    #[test]
    fn brackets_the_words_the_longer_text_adds() {
        assert_eq!(
            with_brackets(
                "Destroy target attacking creature.",
                "Destroy target creature."
            )
            .as_deref(),
            Some("Destroy target [attacking] creature.")
        );
        assert_eq!(
            with_brackets(
                "Destroy all creatures with mana value 2 or less.",
                "Destroy all creatures."
            )
            .as_deref(),
            Some("Destroy all creatures [with mana value 2 or less].")
        );
    }

    #[test]
    fn refuses_texts_that_differ_by_more_than_one_span() {
        assert_eq!(
            with_brackets(
                "Return target creature you control to its owner's hand tapped.",
                "Return target creature to its owner's hand."
            ),
            None
        );
    }
}
