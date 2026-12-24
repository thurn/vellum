// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormhole Serpent {4}{U}
//! Creature — Serpent, 3/5
//!
//! {3}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread c2ef9da6ba04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormholeSerpent
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
