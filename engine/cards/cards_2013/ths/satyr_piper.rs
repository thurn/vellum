// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Piper {2}{G}
//! Creature — Satyr Rogue, 2/1
//!
//! {3}{G}: Target creature must be blocked this turn if able.
// End of the generated card header.
// Provisional (unread fe4d7046257a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrPiper
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustBeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
