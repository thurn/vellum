// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Hollow
//! Legendary Land
//!
//! {T}: Add {C}.
//! {G}, {T}: Regenerate target creature.
// End of the generated card header.
// Phase draft 655874ecdd51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaHollow
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
