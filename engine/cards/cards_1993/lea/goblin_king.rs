// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin King {1}{R}{R}
//! Creature — Goblin, 2/2
//!
//! Other Goblins get +1/+1 and have mountainwalk.
// End of the generated card header.
// Provisional (unread 7e156c8d3bef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinKing
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Subtype(Subtype::Goblin))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::MOUNTAINWALK),
        ],
    })])
    .card();
