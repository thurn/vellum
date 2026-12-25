// Generated from the card store by `just card header`: notes go below the end marker.
//! Gonti's Machinations {B}
//! Enchantment
//!
//! Whenever you lose life for the first time each turn, you get {E}. (You get an energy counter.
//! Damage causes loss of life.)
//! Pay {E}{E}, Sacrifice this enchantment: Each opponent loses 3 life. You gain life equal to the
//! life lost this way.
// End of the generated card header.
// Provisional (unread e78b60b6f09c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GontisMachinations
    .abilities(&[
        Ability::triggered(&const { Trigger::loses_life(Players::You) })
            .first_time_each_turn()
            .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::PayCounters(CounterKind::Energy, 2),
            CostPart::SACRIFICE,
        ]))
        .effect(&sequence(&[
            lose_life(each_opponent(), 3),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
