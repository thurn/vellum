// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk of the Pines {4}{G}
//! Creature — Dryad, 2/5
//!
//! {1}{G}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft b8149577ad91: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkOfThePines
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
