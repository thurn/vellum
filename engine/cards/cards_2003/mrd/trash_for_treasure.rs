// Generated from the card store by `just card header`: notes go below the end marker.
//! Trash for Treasure {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Return target artifact card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrashForTreasure
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
