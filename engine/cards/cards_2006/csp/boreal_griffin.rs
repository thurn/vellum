// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Griffin {3}{W}{W}
//! Snow Creature — Griffin, 3/2
//!
//! Flying
//! {S}: This creature gains first strike until end of turn. ({S} can be paid with one mana from a
//! snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealGriffin
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{S}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
