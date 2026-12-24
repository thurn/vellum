// Generated from the card store by `just card header`: notes go below the end marker.
//! Seething Pathblazer {2}{R}
//! Creature — Elemental Warrior, 2/2
//!
//! Sacrifice an Elemental: This creature gets +2/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 43eb14539fca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeethingPathblazer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Elemental,
        ))]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
