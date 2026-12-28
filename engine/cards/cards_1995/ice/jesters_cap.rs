// Generated from the card store by `just card header`: notes go below the end marker.
//! Jester's Cap {4}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search target player's library for three cards and exile
//! them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JestersCap
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::TAP, CostPart::This(CostAction::Sacrifice)],
    ))
    .target(&TargetSpec::player())
    .effect(&Effect::SearchZones {
        searcher: Players::You,
        owner: &target_player(),
        zones: &[Zone::Library],
        filter: Filter::Any,
        count: Amount::Fixed(3),
        found: Found::Exile,
        either: false,
    })])
    .card();
