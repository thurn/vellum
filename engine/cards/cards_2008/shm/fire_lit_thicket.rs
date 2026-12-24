// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire-Lit Thicket
//! Land
//!
//! {T}: Add {C}.
//! {R/G}, {T}: Add {R}{R}, {R}{G}, or {G}{G}.
// End of the generated card header.
// Provisional (unread abfbe6eb2b67, rulings, ui): `just set debt` says what is left to settle.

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
