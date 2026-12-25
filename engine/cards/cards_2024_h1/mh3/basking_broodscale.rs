// Generated from the card store by `just card header`: notes go below the end marker.
//! Basking Broodscale {1}{G}
//! Creature — Eldrazi Lizard, 2/2
//!
//! Devoid (This card has no color.)
//! {1}{G}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
//! Whenever one or more +1/+1 counters are put on this creature, you may create a 0/1 colorless
//! Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::BaskingBroodscale
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&Effect::Adapt(1)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&may(you(), &create_tokens(you(), &ELDRAZI_SPAWN, 1))),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
