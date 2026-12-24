// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidda Daredevil {1}{R}
//! Creature — Goblin Artificer, 2/1
//!
//! Sacrifice an artifact: This creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 0783437e7a79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxiddaDaredevil
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
