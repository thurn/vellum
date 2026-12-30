// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrakkus the Butcher {3}{R}{G}
//! Legendary Creature — Dragon Peasant, 3/4
//!
//! Trample
//! Whenever Thrakkus attacks, double the power of each Dragon you control until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ThrakkusTheButcher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&modify(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Dragon),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::MultiplyPt {
            factor: 2,
            power: true,
            toughness: false,
        }],
        Duration::EndOfTurn,
    ))])
    .card();
