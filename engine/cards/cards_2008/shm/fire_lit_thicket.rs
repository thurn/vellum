// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire-Lit Thicket
//! Land
//!
//! {T}: Add {C}.
//! {R/G}, {T}: Add {R}{R}, {R}{G}, or {G}{G}.
// End of the generated card header.
// Phase draft abfbe6eb2b67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireLitThicket
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{R/G}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::Red.index()) | (1 << ManaColor::Green.index()),
                2,
            )],
        ),
    ])
    .card();
