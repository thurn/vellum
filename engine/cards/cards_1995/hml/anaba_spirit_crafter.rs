// Generated from the card store by `just card header`: notes go below the end marker.
//! Anaba Spirit Crafter {2}{R}{R}
//! Creature — Minotaur Shaman, 1/3
//!
//! Minotaur creatures get +1/+0.
// End of the generated card header.
// Provisional (unread 42e4d5da669d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnabaSpiritCrafter
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Minotaur),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
