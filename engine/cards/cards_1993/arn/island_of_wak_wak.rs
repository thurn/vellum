// Generated from the card store by `just card header`: notes go below the end marker.
//! Island of Wak-Wak
//! Land
//!
//! {T}: Target creature with flying has base power 0 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IslandOfWakWak
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetBasePower(&Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
