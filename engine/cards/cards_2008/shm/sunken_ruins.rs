// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunken Ruins
//! Land
//!
//! {T}: Add {C}.
//! {U/B}, {T}: Add {U}{U}, {U}{B}, or {B}{B}.
// End of the generated card header.
// Provisional (unread 6947da1a5c5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunkenRuins
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{U/B}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::Blue.index()) | (1 << ManaColor::Black.index()),
                2,
            )],
        ),
    ])
    .card();
