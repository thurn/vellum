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
/// the longer adds to the shorter. Texts that differ by more than added words print the longer
/// text unchanged, so `card-text` fails rather than showing a guess.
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

/// `longer` with each run of words it adds to `shorter` in square brackets, or `None` if
/// `longer` is not `shorter` with words inserted. Where either of two runs could be the added
/// one, the later is, so that "card, [reveal it,] put" keeps the first comma.
fn with_brackets(longer: &str, shorter: &str) -> Option<String> {
    let mut kept = tokens(shorter)
        .into_iter()
        .map(|(start, end)| &shorter[start..end])
        .peekable();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut inside = false;
    for (start, end) in tokens(longer) {
        if kept.next_if_eq(&&longer[start..end]).is_some() {
            inside = false;
        } else if let Some(span) = spans.last_mut().filter(|_| inside) {
            span.1 = end;
        } else {
            spans.push((start, end));
            inside = true;
        }
    }
    if spans.is_empty() || kept.next().is_some() {
        return None;
    }
    let mut out = longer.to_owned();
    for (start, end) in spans.into_iter().rev() {
        out.insert(end, ']');
        out.insert(start, '[');
    }
    Some(out)
}

/// The byte ranges of the words of `text`, with each comma, period, colon and semicolon a
/// word of its own.
fn tokens(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices() {
        let mark = matches!(c, ',' | '.' | ':' | ';');
        if mark || c.is_whitespace() {
            found.extend(start.take().map(|from| (from, at)));
            if mark {
                found.push((at, at + c.len_utf8()));
            }
        } else {
            start.get_or_insert(at);
        }
    }
    found.extend(start.map(|from| (from, text.len())));
    found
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
    fn brackets_each_run_of_added_words() {
        assert_eq!(
            with_brackets(
                "Search your library for a basic land card, reveal it, put it into your hand.",
                "Search your library for a card, put it into your hand."
            )
            .as_deref(),
            Some(
                "Search your library for a [basic land] card, [reveal it,] put it into your hand."
            )
        );
    }

    #[test]
    fn refuses_texts_that_differ_by_more_than_insertions() {
        assert_eq!(
            with_brackets(
                "Return target creature to its owner's hand.",
                "Exile target creature."
            ),
            None
        );
    }
}
