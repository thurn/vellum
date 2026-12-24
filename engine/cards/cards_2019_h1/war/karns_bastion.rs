// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn's Bastion
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 87d1a5eaae51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnsBastion
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::Proliferate),
    ])
    .card();
