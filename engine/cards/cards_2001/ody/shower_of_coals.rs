// Generated from the card store by `just card header`: notes go below the end marker.
//! Shower of Coals {3}{R}{R}
//! Sorcery
//!
//! Shower of Coals deals 2 damage to each of up to three targets.
//! Threshold — Shower of Coals deals 4 damage to each of those permanents and/or players instead if
//! there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::ShowerOfCoals
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 3))
        .effect(&if_else(
            THRESHOLD,
            &deal_damage_to_any_target(4),
            &deal_damage_to_any_target(2),
        ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .card();
