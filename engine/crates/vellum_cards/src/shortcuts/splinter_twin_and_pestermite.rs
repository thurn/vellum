//! Splinter Twin on Pestermite: the enchanted Pestermite taps to make a hasty token copy of
//! itself, and the token's enters trigger untaps the enchanted Pestermite (not the token,
//! which the same name would also match: the enchanted creature is listed first among the
//! candidates), so it can do so again. Every iteration adds one hasty Pestermite token,
//! exiled at the next end step, so the player chooses how many to make, and the tokens win
//! by attacking that turn.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::SplinterTwin,
    summary: "The enchanted Pestermite makes a hasty copy of itself, and the copy untaps it. Each iteration makes one Pestermite token, exiled at the next end step.",
    pieces: &[
        (Card::SplinterTwin, Zone::Battlefield),
        (Card::Pestermite, Zone::Battlefield),
    ],
    needs_one: &[],
    iteration: &[
        // The ability Splinter Twin grants to the enchanted creature.
        ShortcutStep::Activate {
            card: Card::Pestermite,
            ability: ObjectAbility::Granted(0),
        },
        // The ability resolves and creates the token.
        ShortcutStep::Pass,
        // The token's enters trigger resolves.
        ShortcutStep::Pass,
    ],
    answers: &[
        ShortcutAnswer {
            purpose: Purpose::Target,
            pick: ShortcutPick::Named(Card::Pestermite),
        },
        ShortcutAnswer {
            purpose: Purpose::May,
            pick: ShortcutPick::Yes,
        },
    ],
    options: &[],
    outcome: ShortcutOutcome::Times {
        default: 1000,
        max: 1_000_000,
        finish: Finish::AttackWithAll,
    },
};
