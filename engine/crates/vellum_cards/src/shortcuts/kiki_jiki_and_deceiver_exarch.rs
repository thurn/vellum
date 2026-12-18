//! Kiki-Jiki, Mirror Breaker copying Deceiver Exarch: each hasty copy's enters trigger, in its
//! mode that untaps a permanent you control, untaps Kiki-Jiki, which then copies Deceiver
//! Exarch again. Every iteration adds one hasty Deceiver Exarch token (sacrificed at the next
//! end step), so the player chooses how many to make, and the tokens win by attacking that
//! turn.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::KikiJikiMirrorBreaker,
    summary: "Kiki-Jiki copies Deceiver Exarch, and the copy untaps Kiki-Jiki. Each iteration makes one hasty Deceiver Exarch token, sacrificed at the next end step.",
    pieces: &[
        (Card::KikiJikiMirrorBreaker, Zone::Battlefield),
        (Card::DeceiverExarch, Zone::Battlefield),
    ],
    needs_one: &[],
    iteration: &[
        ShortcutStep::Activate {
            card: Card::KikiJikiMirrorBreaker,
            ability: ObjectAbility::own(0),
        },
        // Kiki-Jiki's ability resolves and creates the token.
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
        // Listed first: Kiki-Jiki is not a legal target of its own ability (it is
        // legendary), so this matches only the token's trigger.
        ShortcutAnswer {
            purpose: Purpose::Target,
            pick: ShortcutPick::Named(Card::KikiJikiMirrorBreaker),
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
