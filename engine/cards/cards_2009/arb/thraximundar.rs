// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraximundar {4}{U}{B}{R}
//! Legendary Creature — Zombie Assassin, 6/6
//!
//! Haste
//! Whenever Thraximundar attacks, defending player sacrifices a creature of their choice.
//! Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar.
// End of the generated card header.
// Provisional (unread 73dab2fe194c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thraximundar
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&sacrifice_chosen(
            defending_player(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachPlayer,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
    ])
    .card();
