// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Sengir
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {B}.
//! {2}, {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread 568e873523c5, rulings, ui): `just set debt` says what is left to settle.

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
