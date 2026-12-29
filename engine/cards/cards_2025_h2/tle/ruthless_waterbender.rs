// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Waterbender {1}{B}
//! Creature — Human Soldier Ally, 1/3
//!
//! Waterbend {2}: This creature gets +1/+1 until end of turn. Activate only during your turn.
//! (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays
//! for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessWaterbender
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::generic(2), &[CostPart::waterbend(2)]))
            .during_your_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
