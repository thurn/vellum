//! Kiki-Jiki, Mirror Breaker copying Pestermite: each hasty copy's enters trigger untaps
//! Kiki-Jiki, which then copies Pestermite again. Every iteration adds one hasty Pestermite
//! token (sacrificed at the next end step), so the player chooses how many to make, and the
//! tokens win by attacking that turn.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::KikiJikiMirrorBreaker,
    summary: "Kiki-Jiki copies Pestermite, and the copy untaps Kiki-Jiki. Each iteration makes one hasty Pestermite token, sacrificed at the next end step.",
    pieces: &[
        (Card::KikiJikiMirrorBreaker, Zone::Battlefield),
        (Card::Pestermite, Zone::Battlefield),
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
        // The trigger's target, listed first: Kiki-Jiki is not a legal target of its own
        // ability (it is legendary), so this matches only the token's trigger.
        ShortcutAnswer {
            purpose: Purpose::Target,
            pick: ShortcutPick::Named(Card::KikiJikiMirrorBreaker),
        },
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
