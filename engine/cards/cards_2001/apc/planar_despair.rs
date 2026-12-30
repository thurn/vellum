// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Despair {3}{B}{B}
//! Sorcery
//!
//! Domain — All creatures get -1/-1 until end of turn for each basic land type among lands you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarDespair
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::minus_pt_by(
            &Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
            &Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
        )],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
