// Generated from the card store by `just card header`: notes go below the end marker.
//! Student of Ojutai {3}{W}
//! Creature — Human Monk, 2/4
//!
//! Whenever you cast a noncreature spell, you gain 2 life.
// End of the generated card header.
// Phase draft 6480a9322498: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StudentOfOjutai
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
