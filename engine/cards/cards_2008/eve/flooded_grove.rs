// Generated from the card store by `just card header`: notes go below the end marker.
//! Flooded Grove
//! Land
//!
//! {T}: Add {C}.
//! {G/U}, {T}: Add {G}{G}, {G}{U}, or {U}{U}.
// End of the generated card header.
// Provisional (unread eff6dbcef860, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodedGrove
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{G/U}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::Blue.index()) | (1 << ManaColor::Green.index()),
                2,
            )],
        ),
    ])
    .card();
