// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Vampire {3}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Flying
//! Discard a creature card: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread b36b2d49fd06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
