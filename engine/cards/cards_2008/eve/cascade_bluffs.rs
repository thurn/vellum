// Generated from the card store by `just card header`: notes go below the end marker.
//! Cascade Bluffs
//! Land
//!
//! {T}: Add {C}.
//! {U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}.
// End of the generated card header.
// Provisional (unread 6997cb2e968d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CascadeBluffs
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{U/R}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::Blue.index()) | (1 << ManaColor::Red.index()),
                2,
            )],
        ),
    ])
    .card();
