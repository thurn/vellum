// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Slasher {1}{R}
//! Creature — Lizard Warrior, 1/2
//!
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 724a4835f037: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSlasher
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
