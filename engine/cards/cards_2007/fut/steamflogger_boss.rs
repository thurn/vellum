// Generated from the card store by `just card header`: notes go below the end marker.
//! Steamflogger Boss {3}{R}
//! Creature — Goblin Rigger, 3/3
//!
//! Other Riggers you control get +1/+0 and have haste.
//! If a Rigger you control would assemble a Contraption, it assembles two Contraptions instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteamfloggerBoss
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Rigger),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .wordings(&[Wording::of(0).says_riggers_assemble_twice()])
    .card();
