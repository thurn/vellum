// Generated from the card store by `just card header`: notes go below the end marker.
//! Burlfist Oak {2}{G}{G}
//! Creature — Treefolk, 2/3
//!
//! Whenever you draw a card, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft d1244caeb153: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurlfistOak
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
