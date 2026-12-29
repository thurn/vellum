// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wise Mothman {1}{B}{G}{U}
//! Legendary Creature — Insect Mutant, 3/3
//!
//! Flying
//! Whenever The Wise Mothman enters or attacks, each player gets a rad counter.
//! Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X target
//! creatures, where X is the number of nonland cards milled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_RAD_COUNTER_EACH: Effect = add_player_counters(each_player(), CounterKind::Rad, 1);

pub static CARD: CardDef = Printed::TheWiseMothman
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&A_RAD_COUNTER_EACH),
        whenever_attacks(&A_RAD_COUNTER_EACH).in_paragraph_before(),
        Ability::triggered(&const { Trigger::mills(Players::EachPlayer, nonland(), true) })
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature(),
            ))
            .where_x()
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
