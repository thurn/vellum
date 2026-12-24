// Generated from the card store by `just card header`: notes go below the end marker.
//! Honored Heirloom {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {2}, {T}: Exile target card from a graveyard.
// End of the generated card header.
// Phase draft fc16640b5b3d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonoredHeirloom
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
    ])
    .card();
