// Generated from the card store by `just card header`: notes go below the end marker.
//! Death to Our Enemies {2}{R}
//! Enchantment — Plan
//!
//! Whenever you cast a noncreature spell, create a tapped Treasure token and put a plan counter on
//! this enchantment.
//! When the fourth plan counter is put on this enchantment, sacrifice it. When you do, it deals 7
//! damage divided as you choose among one or two targets.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DeathToOurEnemies
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            create_tapped_tokens(you(), &TREASURE, 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            4,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target().range(1, 2))
            .effect(&deal_divided(7)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);
