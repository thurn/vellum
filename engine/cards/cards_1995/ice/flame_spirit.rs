// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Spirit {4}{R}
//! Creature — Elemental Spirit, 2/3
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 538041b35c8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameSpirit
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
