// Generated from the card store by `just card header`: notes go below the end marker.
//! Rites of Initiation {R}
//! Instant
//!
//! Discard any number of cards at random. Creatures you control get +1/+0 until end of turn for
//! each card discarded this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitesOfInitiation
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_any_number_at_random(you()),
        modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPtBy {
                power: &Amount::ThatMany,
                toughness: &Amount::Fixed(0),
                signs: PtSigns::Plus,
            }],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
