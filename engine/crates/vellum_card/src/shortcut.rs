//! Shortcuts: a loop a player can start with one button instead of repeating its steps
//! by hand, such as casting the same spell again and again until the opponent loses.
//!
//! A shortcut is data, one [`ShortcutDef`] per file in `vellum_cards`' `src/shortcuts/`, the way a
//! card is. The session offers one when its pieces are where the definition says and a trial
//! run on a copy of the game reaches the outcome. It then plays each iteration as real casts,
//! activations, triggers and resolutions, answering the shortcut player's decisions from
//! [`ShortcutDef::answers`], so a card that changes how the loop ends (one that stops a player
//! from losing, say) changes it exactly as it would in play by hand.

use crate::{Castings, ObjectAbility, Purpose, Zone};

/// One shortcut: the cards it needs, one iteration of the loop, how the session answers the
/// decisions an iteration raises, and how many times it repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutDef {
    /// The card the loop repeats; the button names it.
    pub card: &'static str,
    /// One or two sentences the proposal shows: what one iteration does and what it nets.
    pub summary: &'static str,
    /// Cards that must be in these zones, under the human's control or ownership as the zone
    /// implies: controlled on the battlefield, owned in the hand, library, graveyard or exile.
    pub pieces: &'static [(&'static str, Zone)],
    /// Cards of which the loop needs any one in the zone given, as for [`ShortcutDef::pieces`],
    /// such as either of two enchantments that let a spell be cast for free; empty if none.
    /// The session does not read it, because its trial run already decides whether the loop
    /// works. The agents treat these cards as pieces when choosing which cards to keep, and
    /// look for one of them when every other piece is in place.
    pub needs_one: &'static [(&'static str, Zone)],
    /// One iteration, in order.
    pub iteration: &'static [ShortcutStep],
    /// How the session answers each decision the iteration raises for the shortcut's player: the
    /// first answer whose `purpose` matches and whose `pick` names a current candidate. A
    /// decision with no such answer stops the shortcut.
    pub answers: &'static [ShortcutAnswer],
    /// Choices the proposer makes as they propose the shortcut, such as which of two modes
    /// each iteration uses. The answers of each chosen [`ShortcutAlternative`] are tried
    /// before [`ShortcutDef::answers`]. Empty where the loop has no such choice.
    pub options: &'static [ShortcutOption],
    pub outcome: ShortcutOutcome,
}

/// A choice the proposer of a shortcut makes for the whole run, among its alternatives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutOption {
    /// What the proposal calls the choice; unique within its [`ShortcutDef`].
    pub label: &'static str,
    /// The ways the choice can go, the first the default. Each has at least one answer.
    pub alternatives: &'static [ShortcutAlternative],
}

/// One way a [`ShortcutOption`] can go: the answers the session gives, ahead of
/// [`ShortcutDef::answers`], when the proposer picks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutAlternative {
    pub label: &'static str,
    pub answers: &'static [ShortcutAnswer],
}

/// One step of a shortcut's iteration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutStep {
    /// At a priority decision: cast `card` from where [`ShortcutDef::pieces`] puts it, with the
    /// casting options `costs`.
    Cast { card: &'static str, costs: Castings },
    /// At a priority decision: activate `ability` of the permanent `card`.
    Activate {
        card: &'static str,
        ability: ObjectAbility,
    },
    /// At a priority decision: tap the permanent `card` for the mana of its mana ability, which
    /// priority offers on its own when the ability is a plain `{T}` ability that makes mana.
    /// The mana ability uses no stack.
    TapForMana { card: &'static str },
    /// Both players pass until the top of the stack resolves.
    Pass,
}

/// How the session answers one kind of decision during a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutAnswer {
    /// The purpose of the prompt this answers.
    pub purpose: Purpose,
    pub pick: ShortcutPick,
}

/// Which candidate a [`ShortcutAnswer`] picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutPick {
    /// The candidate that is the object, dungeon or room with this name.
    Named(&'static str),
    /// The opponent the proposer chose (a player target or choice): in a game of two, the
    /// other player.
    Opponent,
    /// The shortcut's player.
    You,
    Yes,
    No,
    /// The session's own default answer for this purpose: the payment the engine proposes, or
    /// for a scry, keeping the card on top.
    Default,
}

/// How long a shortcut runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutOutcome {
    /// Repeat until the game ends. Offered only if the trial run ends the game with the shortcut's
    /// player winning.
    Win,
    /// The player chooses how many iterations, from 1 to `max`, starting at `default`.
    /// `finish` says how the agents learn whether the loop wins this turn.
    Times {
        default: u32,
        max: u32,
        finish: Finish,
    },
}

/// What the agents' trial run does after the iterations of a [`ShortcutOutcome::Times`] loop
/// to see whether the loop wins this turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// Nothing: the agents never start this loop by themselves.
    None,
    /// The loop's player attacks with every creature that can attack in the next combat this
    /// turn, and the opponents block as the rollout policy would.
    AttackWithAll,
}

impl ShortcutDef {
    /// What is wrong with this definition's [`ShortcutDef::options`], if anything: an option
    /// with no alternative, an alternative with no answer, or two options with one label.
    #[must_use]
    pub const fn problem(&self) -> Option<&'static str> {
        let mut i = 0;
        while i < self.options.len() {
            let option = &self.options[i];
            if option.alternatives.is_empty() {
                return Some("a shortcut option has no alternative");
            }
            let mut j = 0;
            while j < option.alternatives.len() {
                if option.alternatives[j].answers.is_empty() {
                    return Some("a shortcut alternative has no answer");
                }
                j += 1;
            }
            let mut k = 0;
            while k < i {
                if same(self.options[k].label.as_bytes(), option.label.as_bytes()) {
                    return Some("two options of a shortcut have the same label");
                }
                k += 1;
            }
            i += 1;
        }
        None
    }

    /// Fails the build where it is evaluated as a constant, as `vellum_cards`' generated
    /// shortcut table does for every entry, when [`ShortcutDef::problem`] finds a problem.
    ///
    /// # Panics
    ///
    /// When [`ShortcutDef::problem`] is some.
    pub const fn check(&self) {
        if let Some(problem) = self.problem() {
            panic!("{}", problem);
        }
    }
}

/// Whether `a` and `b` hold the same bytes, in a constant.
const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: ShortcutAnswer = ShortcutAnswer {
        purpose: Purpose::Target,
        pick: ShortcutPick::Opponent,
    };

    fn with(options: &'static [ShortcutOption]) -> ShortcutDef {
        ShortcutDef {
            card: "Loop",
            summary: "Loops.",
            pieces: &[],
            needs_one: &[],
            iteration: &[ShortcutStep::Pass],
            answers: &[],
            options,
            outcome: ShortcutOutcome::Win,
        }
    }

    const fn option(
        label: &'static str,
        alternatives: &'static [ShortcutAlternative],
    ) -> ShortcutOption {
        ShortcutOption {
            label,
            alternatives,
        }
    }

    const ALTERNATIVES: &[ShortcutAlternative] = &[
        ShortcutAlternative {
            label: "Them",
            answers: &[ANSWER],
        },
        ShortcutAlternative {
            label: "You",
            answers: &[ShortcutAnswer {
                purpose: Purpose::Target,
                pick: ShortcutPick::You,
            }],
        },
    ];

    #[test]
    fn options_with_distinct_labels_and_answered_alternatives_pass() {
        static OPTIONS: &[ShortcutOption] = &[
            option("Target", ALTERNATIVES),
            option("Mode", ALTERNATIVES),
        ];
        assert_eq!(with(&[]).problem(), None);
        assert_eq!(with(OPTIONS).problem(), None);
    }

    #[test]
    fn an_alternative_without_answers_is_a_problem() {
        static OPTIONS: &[ShortcutOption] = &[option(
            "Target",
            &[ShortcutAlternative {
                label: "Them",
                answers: &[],
            }],
        )];
        assert_eq!(
            with(OPTIONS).problem(),
            Some("a shortcut alternative has no answer")
        );
    }

    #[test]
    fn an_option_without_alternatives_is_a_problem() {
        static OPTIONS: &[ShortcutOption] = &[option("Target", &[])];
        assert_eq!(
            with(OPTIONS).problem(),
            Some("a shortcut option has no alternative")
        );
    }

    #[test]
    fn two_options_with_one_label_are_a_problem() {
        static OPTIONS: &[ShortcutOption] = &[
            option("Target", ALTERNATIVES),
            option("Mode", ALTERNATIVES),
            option("Target", ALTERNATIVES),
        ];
        assert_eq!(
            with(OPTIONS).problem(),
            Some("two options of a shortcut have the same label")
        );
    }
}
