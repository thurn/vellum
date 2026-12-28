// Generated from the card store by `just card header`: notes go below the end marker.
//! Chilling Shade {2}{B}
//! Snow Creature — Shade, 1/1
//!
//! Flying
//! {S}: This creature gets +1/+1 until end of turn. ({S} can be paid with one mana from a snow
//! source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillingShade
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{S}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
