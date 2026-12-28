// Generated from the card store by `just card header`: notes go below the end marker.
//! Ohran Yeti {3}{R}
//! Snow Creature — Yeti, 3/3
//!
//! {2}{S}: Target snow creature gains first strike until end of turn. ({S} can be paid with one
//! mana from a snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OhranYeti
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{S}")))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Supertypes(Supertypes::SNOW),
        ])))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
