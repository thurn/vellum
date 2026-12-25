// Generated from the card store by `just card header`: notes go below the end marker.
//! Wooded Bastion
//! Land
//!
//! {T}: Add {C}.
//! {G/W}, {T}: Add {G}{G}, {G}{W}, or {W}{W}.
// End of the generated card header.
// Provisional (unread e411a50ab61d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodedBastion
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{G/W}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index()) | (1 << ManaColor::Green.index()),
                2,
            )],
        ),
    ])
    .card();
