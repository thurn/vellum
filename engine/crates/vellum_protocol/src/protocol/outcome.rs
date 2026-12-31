//! How a game ended, and the abilities that name its cause.

use serde::{Deserialize, Serialize};

use super::{Side, Stall};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OutcomeView {
    Win {
        winner: Side,
        /// Why the other player lost.
        reason: LossReason,
        /// The card that made them lose, when one did and the session saw it.
        by: Option<Culprit>,
        /// The winner's teammates, who win with them, those who had lost included
        /// ([CR 104.2c](https://yawgatog.com/resources/magic-rules/#R1042c)).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        with: Vec<Side>,
    },
    Draw,
    /// The engine gave up when a budget or capacity ran out; not a rules outcome.
    Stalled {
        reason: Stall,
    },
}

impl OutcomeView {
    /// Whether `side` won: as the winner, or with them.
    #[must_use]
    pub fn won(&self, side: Side) -> bool {
        matches!(self, OutcomeView::Win { winner, with, .. } if *winner == side || with.contains(&side))
    }
}

/// Why a player lost the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LossReason {
    /// [CR 704.5a](https://yawgatog.com/resources/magic-rules/#R7045a): "If a player has 0 or
    /// less life, that player loses the game."
    Life,
    /// [CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b): "If a player attempted
    /// to draw a card from a library with no cards in it since the last time state-based
    /// actions were checked, that player loses the game."
    Library,
    /// An effect had the other player win
    /// ([CR 104.2b](https://yawgatog.com/resources/magic-rules/#R1042b)): "An effect may state
    /// that a player wins the game."
    Effect,
    /// [CR 104.3a](https://yawgatog.com/resources/magic-rules/#R1043a): "A player can concede
    /// the game at any time."
    Concede,
    /// [CR 704.5c](https://yawgatog.com/resources/magic-rules/#R7045c): "If a player has ten
    /// or more poison counters, that player loses the game."
    Poison,
    /// [CR 704.6c](https://yawgatog.com/resources/magic-rules/#R7046c): "In a Commander game,
    /// a player who's been dealt 21 or more combat damage by the same commander over the course
    /// of the game loses the game."
    CommanderDamage,
}

/// The card that ended the game: the one whose effect had a player win or lose, or the source
/// of the damage that took a player's last life.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Culprit {
    /// The name of its face.
    pub name: String,
    /// Which of its abilities did it, as its card's text orders them; none for a spell, or
    /// for damage.
    pub ability: Option<AbilityRef>,
    /// The ability's rules text, when the printed text of its face has no paragraph that
    /// says it ([`StackItem::Ability`](super::StackItem::Ability)'s `text`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// One of a face's abilities, as its rules text finds it: the `nth` of its `kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityRef {
    pub kind: AbilityClass,
    pub nth: u8,
}

/// The kinds of ability a face's rules text tells apart
/// ([CR 113.3](https://yawgatog.com/resources/magic-rules/#R1133)): "There are four general
/// categories of abilities", of which spell abilities have no paragraph of their own and mana
/// abilities are written as activated ones are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AbilityClass {
    Triggered,
    Activated,
    /// A static ability, one that creates a replacement effect included.
    Static,
}

/// Whether a printed paragraph supplies an activated ability for a protocol ability reference.
/// The session uses this when deciding whether to send rendered rules text. The client uses
/// it when building the ability plate that the reference identifies.
///
/// [CR 602.1] describes the format as "[Cost]: [Effect.] [Activation instructions (if any).]"
/// A colon in a keyword's unquoted reminder text also counts, as in "Cycling {2} ({2}, Discard
/// this card: Draw a card.)" ([CR 702.29a]). A bare parenthetical or a quoted activation inside
/// reminder text supplies no plate.
///
/// [CR 602.1]: https://yawgatog.com/resources/magic-rules/#R6021
/// [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
#[must_use]
pub fn is_activated_ability_paragraph(paragraph: &str) -> bool {
    let (before, reminder) = paragraph.split_once('(').unwrap_or((paragraph, ""));
    before.contains(':')
        || (!before.trim().is_empty()
            && reminder
                .split(['"', '\u{201c}', '\u{201d}'])
                .step_by(2)
                .any(|part| part.contains(':')))
}

/// The words of `paragraph` before its reminder text, where it says reconfigure: "Reconfigure
/// {2}". That one paragraph says two activated abilities, the one that attaches the Equipment
/// and then the one that unattaches it ([CR 702.151a]: "Reconfigure represents two activated
/// abilities."), so it counts twice where a protocol ability reference counts paragraphs. The
/// stack shows either ability as these words alone (`sybcO8S7x6A 15:34.5`).
///
/// [CR 702.151a]: https://yawgatog.com/resources/magic-rules/#R702151a
#[must_use]
pub fn reconfigure_words(paragraph: &str) -> Option<&str> {
    let words = paragraph
        .split_once('(')
        .map_or(paragraph, |(words, _)| words);
    words.starts_with("Reconfigure {").then(|| words.trim_end())
}

/// What the choice between reconfigure's two abilities says of each, the attaching one first,
/// where `words` are [`reconfigure_words`] with the cost to pay (`sybcO8S7x6A 15:32.83`).
#[must_use]
pub fn reconfigure_choices(words: &str) -> [String; 2] {
    [
        format!("{words} (Attach to target creature you control.)"),
        format!("{words} (Unattach from a creature.)"),
    ]
}

/// The words of `paragraph` before its reminder text, where it says a special action taken from
/// the hand: "Plot {1}{R}", "Foretell {W}" or "Suspend 3—{R}"
/// ([CR 116.2](https://yawgatog.com/resources/magic-rules/#R1162): "There are twelve special
/// actions"). The choice of ways to use a card shows them alone, as Arena shows plot's
/// (`KjeB9GiU-3c` 1:21:23.33). "Suspend X—{X}{3}{U}. X can't be 0." is shown without its second
/// sentence, since the question for X offers no 0.
#[must_use]
pub fn special_action_words(paragraph: &str) -> Option<&str> {
    let words = paragraph
        .split_once('(')
        .map_or(paragraph, |(words, _)| words)
        .trim_end();
    let words = words.strip_suffix(". X can't be 0.").unwrap_or(words);
    let costs = |rest: &str| {
        rest.starts_with([' ', '—'])
            && (rest.contains('{') || rest.contains('—'))
            && !rest.contains(['.', ':'])
    };
    (["Plot", "Foretell", "Suspend"].iter())
        .any(|keyword| words.strip_prefix(keyword).is_some_and(costs))
        .then_some(words)
}

/// Whether a printed paragraph says a triggered ability, for a protocol ability reference.
/// The session and the client count paragraphs with this as they do with
/// [`is_activated_ability_paragraph`], so they agree on which paragraph a reference names.
///
/// [CR 603.1](https://yawgatog.com/resources/magic-rules/#R6031): "Triggered abilities have
/// a trigger condition and an effect. They are written as '[When/Whenever/At] [trigger
/// condition or event], [effect]. [Instructions (if any).]'" A keyword whose reminder text
/// says one, as offspring's does, counts too, and so does one that begins with an ability word
/// or a flavor word, as "Landfall — Whenever a land you control enters, ..." does
/// ([CR 207.2c](https://yawgatog.com/resources/magic-rules/#R2072c)): "An ability word appears
/// in italics at the beginning of some abilities." Ward and prowess count even without
/// reminder text. So does a Case's "To solve", whose trigger only its reminder text says
/// ([CR 720.3a](https://yawgatog.com/resources/magic-rules/#R7203a)): "“To solve — [condition]”
/// means “At the beginning of your end step, if [condition] and this Case is not solved, this
/// Case becomes solved.”"
#[must_use]
pub fn is_triggered_ability_paragraph(paragraph: &str) -> bool {
    let condition = after_label(paragraph);
    let lead = ["When", "Whenever", "At"]
        .iter()
        .any(|word| condition.strip_prefix(word).is_some_and(word_ends));
    let reminder = paragraph.split_once('(').is_some_and(|(_, inside)| {
        ["when", "When", "whenever", "Whenever", "At the beginning"]
            .iter()
            .any(|word| has_word(inside, word))
    });
    lead || reminder || lists_triggered_keyword(paragraph) || paragraph.starts_with("To solve — ")
}

/// Prowess ([CR 702.108a](https://yawgatog.com/resources/magic-rules/#R702108a)) triggers
/// on a noncreature cast. A Monk token may say only "Prowess".
/// A keyword line can also list ward: "Ward—Discard a card.", or
/// "Flying, ward {2}". [CR 702.21a](https://yawgatog.com/resources/magic-rules/#R70221a):
/// "Ward is a triggered ability. Ward [cost] means “Whenever this permanent becomes the target
/// of a spell or ability an opponent controls, counter that spell or ability unless that player
/// pays [cost].”" A paragraph that gives ward to something, as "Equipped creature has ward {1}."
/// does, says a static ability.
fn lists_triggered_keyword(paragraph: &str) -> bool {
    let keywords = paragraph.split_once('(').map_or(paragraph, |(k, _)| k);
    keywords.split(", ").any(|keyword| {
        if keyword.trim_end().eq_ignore_ascii_case("prowess") {
            return true;
        }
        ["Ward", "ward"].iter().any(|word| {
            keyword
                .strip_prefix(word)
                .is_some_and(|cost| cost.starts_with('—') || cost.starts_with(" {"))
        })
    })
}

/// The paragraph after the ability word, flavor word or anchor word it begins with ("• Khans —
/// At the beginning of ..."), or all of it when it begins with none. A chapter ability's
/// numbers are no such word: the session sends a chapter's text itself, so its paragraph is not
/// counted ([CR 714.2](https://yawgatog.com/resources/magic-rules/#R7142)). Nor is one inside
/// quotation marks, which begins an ability that the paragraph gives to something.
fn after_label(paragraph: &str) -> &str {
    match paragraph.split_once(" — ") {
        Some((label, rest))
            if !label.contains(['"', '\u{201c}'])
                && !label
                    .chars()
                    .all(|c| matches!(c, 'I' | 'V' | 'X' | ',' | ' ')) =>
        {
            rest
        }
        _ => paragraph,
    }
}

/// Whether `text` holds `word` as a whole word.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let starts = text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        starts && word_ends(&text[at + word.len()..])
    })
}

/// Whether the text after a word, `rest`, ends that word.
fn word_ends(rest: &str) -> bool {
    rest.chars().next().is_none_or(|c| !c.is_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::special_action_words;

    #[test]
    fn a_special_action_is_shown_by_its_keyword_and_cost() {
        for (paragraph, words) in [
            (
                "Suspend 1—{R} (Rather than cast this card from your hand, you may pay {R}.)",
                Some("Suspend 1—{R}"),
            ),
            (
                "Suspend X—{X}{3}{U}. X can't be 0.",
                Some("Suspend X—{X}{3}{U}"),
            ),
            (
                "Suspend X—{X}{G}{G}. X can't be 0. (Rather than cast this card from your hand, \
                 you may pay {X}{G}{G}.)",
                Some("Suspend X—{X}{G}{G}"),
            ),
            ("Suspend target creature. It loses flying.", None),
        ] {
            assert_eq!(special_action_words(paragraph), words, "{paragraph}");
        }
    }
}
