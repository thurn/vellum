// Generated from the card store by `just card header`: notes go below the end marker.
//! Peema Trailblazer {2}{G}
//! Creature — Elephant Warrior, 3/3
//!
//! Trample
//! Whenever this creature deals combat damage to a player, you get that many {E} (energy counters).
//! Exhaust — Pay six {E}: Put two +1/+1 counters on this creature. Then draw cards equal to the
//! greatest power among creatures you control. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeemaTrailblazer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::Carried,
            },
        ),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            6,
        )]))
        .exhaust()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            Effect::Draw {
                player: you(),
                count: Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();
