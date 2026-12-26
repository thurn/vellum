// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Helix {1}{R}{W}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a permanent.
//! Foundry Helix deals 4 damage to any target. If the sacrificed permanent was an artifact, you
//! gain 4 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundryHelix
    .additional_cost(&[CostPart::sacrifice(Filter::Any)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Sacrifice),
                    Filter::Types(Types::ARTIFACT),
                ),
                &gain_life(you(), 4),
            ),
        ]))])
    .card();
