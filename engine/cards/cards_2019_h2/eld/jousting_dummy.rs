// Generated from the card store by `just card header`: notes go below the end marker.
//! Jousting Dummy {2}
//! Artifact Creature — Scarecrow Knight, 2/1
//!
//! {3}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 48f5e8aab0e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoustingDummy
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
