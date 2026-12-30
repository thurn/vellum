// Generated from the card store by `just card header`: notes go below the end marker.
//! Ominous Cemetery
//! Land
//!
//! {T}: Add {C}.
//! {5}, {T}, Exile this land: Target creature's owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OminousCemetery
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{5}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .target(&TargetSpec::creature())
        .effect(&shuffle_into(owner_of(target()), target())),
    ])
    .card();
