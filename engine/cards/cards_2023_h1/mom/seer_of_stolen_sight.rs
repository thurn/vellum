// Generated from the card store by `just card header`: notes go below the end marker.
//! Seer of Stolen Sight {2}{B}
//! Creature — Phyrexian Warlock, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever one or more artifacts and/or creatures you control are put into a graveyard from the
//! battlefield, surveil 1. (Look at the top card of your library. You may put that card into your
//! graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS_DIE: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::SeerOfStolenSight
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&YOURS_DIE).effect(&surveil(you(), 1))])
    .card();
