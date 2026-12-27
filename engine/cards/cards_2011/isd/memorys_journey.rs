// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory's Journey {1}{U}
//! Instant
//!
//! Target player shuffles up to three target cards from their graveyard into their library.
//! Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorysJourney
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
        ])
        .effect(&shuffle_into(target_player(), nth_target(1)))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
