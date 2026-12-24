// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Hollow
//! Legendary Land
//!
//! {T}: Add {C}.
//! {G}, {T}: Regenerate target creature.
// End of the generated card header.
// Provisional (unread 655874ecdd51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaHollow
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
