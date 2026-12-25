// Generated from the card store by `just card header`: notes go below the end marker.
//! Legolas, Counter of Kills {2}{G}{U}
//! Legendary Creature — Elf Archer, 2/3
//!
//! Reach
//! Whenever you scry, if Legolas is tapped, you may untap it. Do this only once each turn.
//! Whenever a creature an opponent controls dies, put a +1/+1 counter on Legolas.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::LegolasCounterOfKills
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::scries(Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .do_only_once_each_turn()
            .effect(&may(you(), &Effect::Untap(this()))),
        Ability::triggered(&THEIR_CREATURE_DIES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
