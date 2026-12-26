// Generated from the card store by `just card header`: notes go below the end marker.
//! Hailstorm Valkyrie {3}{B}
//! Snow Creature — Angel Wizard, 2/2
//!
//! Flying, trample
//! {S}{S}: This creature gets +2/+2 until end of turn. ({S} can be paid with one mana from a snow
//! source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HailstormValkyrie
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{S}{S}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
