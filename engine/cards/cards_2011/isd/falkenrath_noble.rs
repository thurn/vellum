// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Noble {3}{B}
//! Creature — Vampire Noble, 2/2
//!
//! Flying
//! Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 691434577dc4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathNoble
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        lose_life(target_player(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
