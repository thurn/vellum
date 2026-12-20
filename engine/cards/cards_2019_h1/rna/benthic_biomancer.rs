// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthic Biomancer {U}
//! Creature — Merfolk Wizard Mutant, 1/1
//!
//! {1}{U}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
//! Whenever one or more +1/+1 counters are put on this creature, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 1add6ae8fa9e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenthicBiomancer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&Effect::Adapt(1)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
