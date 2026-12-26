// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostwalla {2}{G}
//! Snow Creature — Lizard, 2/2
//!
//! {S}: This creature gets +2/+2 until end of turn. Activate only once each turn. ({S} can be paid
//! with one mana from a snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frostwalla
    .abilities(&[Ability::activated(Cost::mana(mana("{S}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
