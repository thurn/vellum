// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfur Elemental {2}{R}
//! Creature — Elemental, 3/2
//!
//! Flash
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! White creatures get +1/-1.
// End of the generated card header.
// Phase draft 0c0a90acca38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulfurElemental
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::split_second(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, -1)],
        }),
    ])
    .card();
