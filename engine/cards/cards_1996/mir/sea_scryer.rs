// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Scryer {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {U}.
// End of the generated card header.
// Provisional (unread d7ce95a93673, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaScryer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Blue),
        ),
    ])
    .card();
