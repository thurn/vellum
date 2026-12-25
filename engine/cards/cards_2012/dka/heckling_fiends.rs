// Generated from the card store by `just card header`: notes go below the end marker.
//! Heckling Fiends {2}{R}
//! Creature — Devil, 2/2
//!
//! {2}{R}: Target creature attacks this turn if able.
// End of the generated card header.
// Provisional (unread efae80da6670, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HecklingFiends
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
