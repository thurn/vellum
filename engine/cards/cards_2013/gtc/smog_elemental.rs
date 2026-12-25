// Generated from the card store by `just card header`: notes go below the end marker.
//! Smog Elemental {4}{B}{B}
//! Creature — Elemental, 3/3
//!
//! Flying
//! Creatures with flying your opponents control get -1/-1.
// End of the generated card header.
// Provisional (unread 69e0d7b35d48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmogElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
