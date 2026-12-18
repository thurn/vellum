//! Splinter Twin on Deceiver Exarch: the enchanted Deceiver Exarch taps to make a hasty token
//! copy of itself, and the token's enters trigger, in its mode that untaps a permanent you
//! control, untaps the enchanted Deceiver Exarch. Every iteration adds one hasty Deceiver
//! Exarch token, exiled at the next end step, so the player chooses how many to make, and
//! the tokens win by attacking that turn.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::SplinterTwin,
    summary: "The enchanted Deceiver Exarch makes a hasty copy of itself, and the copy untaps it. Each iteration makes one Deceiver Exarch token, exiled at the next end step.",
    pieces: &[
        (Card::SplinterTwin, Zone::Battlefield),
        (Card::DeceiverExarch, Zone::Battlefield),
    ],
    needs_one: &[],
    iteration: &[
        // The ability Splinter Twin grants to the enchanted creature.
        ShortcutStep::Activate {
            card: Card::DeceiverExarch,
            ability: ObjectAbility::Granted(0),
        },
        // The ability resolves and creates the token.
        ShortcutStep::Pass,
        // The token's enters trigger resolves.
        ShortcutStep::Pass,
    ],
    answers: &[
        // The trigger's first mode: "Untap target permanent you control."
        ShortcutAnswer {
            purpose: Purpose::Modes,
            pick: ShortcutPick::Default,
        },
        ShortcutAnswer {
            purpose: Purpose::Target,
            pick: ShortcutPick::Named(Card::DeceiverExarch),
        },
    ],
    options: &[],
    outcome: ShortcutOutcome::Times {
        default: 1000,
        max: 1_000_000,
        finish: Finish::AttackWithAll,
    },
};
