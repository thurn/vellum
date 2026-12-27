// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormented Thoughts {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Target player discards a number of cards equal to the sacrificed creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormentedThoughts
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        })])
    .card();
