// Generated from the card store by `just card header`: notes go below the end marker.
//! Fetid Heath
//! Land
//!
//! {T}: Add {C}.
//! {W/B}, {T}: Add {W}{W}, {W}{B}, or {B}{B}.
// End of the generated card header.
// Provisional (unread 7375754ef47c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FetidHeath
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{W/B}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index()) | (1 << ManaColor::Black.index()),
                2,
            )],
        ),
    ])
    .card();
