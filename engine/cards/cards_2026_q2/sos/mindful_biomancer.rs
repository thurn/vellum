// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindful Biomancer {1}{G}
//! Creature — Dryad Druid, 2/2
//!
//! When this creature enters, you gain 1 life.
//! {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft fdc704fa4c1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindfulBiomancer
    .abilities(&[
        when_enters(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
