// Generated from the card store by `just card header`: notes go below the end marker.
//! Steamclaw {2}
//! Artifact
//!
//! {3}, {T}: Exile target card from a graveyard.
//! {1}, Sacrifice this artifact: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread eaadf4e01d7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Steamclaw
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
    ])
    .card();
