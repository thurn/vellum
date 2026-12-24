// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearless Pup {R}
//! Creature — Wolf, 1/1
//!
//! First strike
//! Boast — {2}{R}: This creature gets +2/+0 until end of turn. (Activate only if this creature
//! attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 112f81afabfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearlessPup
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .boast()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
