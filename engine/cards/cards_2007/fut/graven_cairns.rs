// Generated from the card store by `just card header`: notes go below the end marker.
//! Graven Cairns
//! Land
//!
//! {T}: Add {C}.
//! {B/R}, {T}: Add {B}{B}, {B}{R}, or {R}{R}.
// End of the generated card header.
// Phase draft c6692f2e72a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravenCairns
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{B/R}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::Black.index()) | (1 << ManaColor::Red.index()),
                2,
            )],
        ),
    ])
    .card();
