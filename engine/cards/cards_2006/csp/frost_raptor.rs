// Generated from the card store by `just card header`: notes go below the end marker.
//! Frost Raptor {2}{U}
//! Snow Creature — Bird, 2/2
//!
//! Flying
//! {S}{S}: This creature gains shroud until end of turn. ({S} can be paid with one mana from a snow
//! source. A creature with shroud can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{S}{S}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
