// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Graveyard
//! Land
//!
//! {T}: Add {C}.
//! {T}: Regenerate target Elephant.
// End of the generated card header.
// Phase draft 8fc4a7cef7e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElephantGraveyard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Elephant),
            ))
            .effect(&regenerate(target())),
    ])
    .card();
