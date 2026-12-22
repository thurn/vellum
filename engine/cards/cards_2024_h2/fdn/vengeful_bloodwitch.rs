// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Bloodwitch {1}{B}
//! Creature — Vampire Warlock, 1/1
//!
//! Whenever this creature or another creature you control dies, target opponent loses 1 life and
//! you gain 1 life.
// End of the generated card header.
// Phase draft 9c9cc3697d13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VengefulBloodwitch
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ]))])
    .card();
