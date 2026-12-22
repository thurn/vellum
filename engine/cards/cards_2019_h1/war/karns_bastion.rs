// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn's Bastion
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Phase draft 87d1a5eaae51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnsBastion
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::Proliferate),
    ])
    .card();
