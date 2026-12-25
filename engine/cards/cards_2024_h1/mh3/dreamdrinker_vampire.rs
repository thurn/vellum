// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamdrinker Vampire {1}{B}
//! Creature — Vampire, 2/1
//!
//! Lifelink
//! {1}{B}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
//! Whenever one or more +1/+1 counters are put on this creature, it gains menace until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamdrinkerVampire
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&Effect::Adapt(1)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
