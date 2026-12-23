// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Sengir
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {B}.
//! {2}, {T}: Add {U} or {R}.
// End of the generated card header.
// Phase draft 568e873523c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastleSengir
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Black),
        ),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet {
                colors: 0b00_1010,
                amount: 1,
            },
        ),
    ])
    .card();
