// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunatic Pandora {1}
//! Legendary Artifact
//!
//! {2}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
//! {6}, {T}, Sacrifice Lunatic Pandora: Destroy target nonland permanent.
// End of the generated card header.
// Phase draft 0f28699ba17d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunaticPandora
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .card();
