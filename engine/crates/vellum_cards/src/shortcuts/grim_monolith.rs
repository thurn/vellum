//! Grim Monolith with Power Artifact attached: the Monolith taps for {C}{C}{C}, and Power
//! Artifact takes {2} off the {4} that untaps it, so each tap and untap nets {C}. The player
//! chooses how many times to repeat it.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::GrimMonolith,
    pieces: &[
        (Card::GrimMonolith, Zone::Battlefield),
        (Card::PowerArtifact, Zone::Battlefield),
    ],
    needs_one: &[],
    iteration: &[
        // The mana ability, which uses no stack, then the untap ability, which does.
        ShortcutStep::TapForMana {
            card: Card::GrimMonolith,
        },
        ShortcutStep::Activate {
            card: Card::GrimMonolith,
            ability: ObjectAbility::own(2),
        },
        ShortcutStep::Pass,
    ],
    answers: &[ShortcutAnswer {
        purpose: Purpose::Mana,
        pick: ShortcutPick::Default,
    }],
    outcome: ShortcutOutcome::Times {
        default: 100,
        max: 1_000_000,
    },
};
