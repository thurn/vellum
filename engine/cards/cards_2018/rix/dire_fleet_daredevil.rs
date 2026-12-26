// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Daredevil {1}{R}
//! Creature — Human Pirate, 2/1
//!
//! First strike
//! When this creature enters, exile target instant or sorcery card from an opponent's graveyard.
//! You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell
//! would be put into a graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetDaredevil
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&sequence(&[
        exile(target()),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.any_mana().exiled_instead(),
        ),
    ]))
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::Owned(&Players::EachOpponent),
    ])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
