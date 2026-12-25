// Generated from the card store by `just card header`: notes go below the end marker.
//! Rugged Prairie
//! Land
//!
//! {T}: Add {C}.
//! {R/W}, {T}: Add {R}{R}, {R}{W}, or {W}{W}.
// End of the generated card header.
// Provisional (unread 46b9281a9402, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuggedPrairie
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{R/W}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index()) | (1 << ManaColor::Red.index()),
                2,
            )],
        ),
    ])
    .card();
