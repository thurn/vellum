// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of the Fates {1}{B}{B}
//! Creature — Human Assassin, 3/2
//!
//! Deathtouch
//! Heroic — Whenever you cast a spell that targets this creature, each opponent sacrifices a
//! creature of their choice.
// End of the generated card header.
// Phase draft 8957d0260b7f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfTheFates
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&sacrifice_chosen(
                each_opponent(),
                Filter::Types(Types::CREATURE),
                1,
            )),
    ])
    .card();
