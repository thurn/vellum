// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk Spider {1}{B}{G}
//! Creature — Spider, 1/4
//!
//! Reach
//! Whenever this creature deals combat damage to a creature, put a -1/-1 counter on that creature.
//! Whenever you put one or more -1/-1 counters on a creature, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (unread 355647dc564b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&add_counters(
            that_card(),
            CounterKind::MinusOne,
            1,
        )),
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::MinusOne),
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .batched()
                .whose(Players::You)
            },
        )
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
