// Generated from the card store by `just card header`: notes go below the end marker.
//! Twilight Mire
//! Land
//!
//! {T}: Add {C}.
//! {B/G}, {T}: Add {B}{B}, {B}{G}, or {G}{G}.
// End of the generated card header.
// Provisional (unread 851879b09cfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwilightMire
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{B/G}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::Black.index()) | (1 << ManaColor::Green.index()),
                2,
            )],
        ),
    ])
    .card();
