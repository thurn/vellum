// Generated from the card store by `just card header`: notes go below the end marker.
//! Rashka the Slayer {3}{W}{W}
//! Legendary Creature — Human Archer, 3/3
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever Rashka blocks one or more black creatures, Rashka gets +1/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RashkaTheSlayer
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::blocks_one_or_more(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ])))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
