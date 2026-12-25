// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of the High City
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}, Sacrifice this land: You become the monarch.
// End of the generated card header.
// Provisional (unread 21676d2eb493, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroneOfTheHighCity
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&become_monarch(you())),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
