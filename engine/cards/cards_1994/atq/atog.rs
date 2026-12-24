// Generated from the card store by `just card header`: notes go below the end marker.
//! Atog {1}{R}
//! Creature — Atog, 1/2
//!
//! Sacrifice an artifact: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 65c8fadccd66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Atog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
