// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastline Chimera {3}{U}
//! Creature — Chimera, 1/5
//!
//! Flying
//! {1}{W}: This creature can block an additional creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastlineChimera
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlockAdditional(this(), 1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
