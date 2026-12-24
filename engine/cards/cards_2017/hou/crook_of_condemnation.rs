// Generated from the card store by `just card header`: notes go below the end marker.
//! Crook of Condemnation {2}
//! Artifact
//!
//! {1}, {T}: Exile target card from a graveyard.
//! {1}, Exile this artifact: Exile all graveyards.
// End of the generated card header.
// Provisional (unread acaa442217f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrookOfCondemnation
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::This(CostAction::Exile)])).effect(
            &exile(Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Any,
            }),
        ),
    ])
    .card();
