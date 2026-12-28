// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Centaur {1}{G}
//! Snow Creature — Centaur Warrior, 2/2
//!
//! {S}: This creature gets +1/+1 until end of turn. Activate only once each turn. ({S} can be paid
//! with one mana from a snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealCentaur
    .abilities(&[Ability::activated(Cost::mana(mana("{S}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
