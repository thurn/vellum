// Generated from the card store by `just card header`: notes go below the end marker.
//! Mazirek, Kraul Death Priest {3}{B}{G}
//! Legendary Creature — Insect Shaman, 2/2
//!
//! Flying
//! Whenever a player sacrifices another permanent, put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Phase draft 9c253d46d78e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazirekKraulDeathPriest
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::EachPlayer,
                vellum_card::Subject::Another(Filter::Any),
            )
        },
    )
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
