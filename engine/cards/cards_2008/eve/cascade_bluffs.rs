// Generated from the card store by `just card header`: notes go below the end marker.
//! Cascade Bluffs
//! Land
//!
//! {T}: Add {C}.
//! {U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}.
// End of the generated card header.
// Phase draft 6997cb2e968d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
