// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of Dementia {2}
//! Artifact
//!
//! Sacrifice a creature: Target player mills cards equal to the sacrificed creature's power.
// End of the generated card header.
// Provisional (unread d7f58043a6a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AltarOfDementia
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        }),
    ])
    .card();
