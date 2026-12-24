// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Inspiring Leader {4}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 5
//!
//! +2: You gain 2 life. Put two +1/+1 counters on up to one target creature.
//! −3: Exile target creature. Its controller gains 2 life.
//! −10: Creatures you control gain flying and double strike until end of turn.
// End of the generated card header.
// Phase draft 5035bf1bdc8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjaniInspiringLeader
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                gain_life(you(), 2),
                add_counters(target(), CounterKind::PlusOne, 2),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile(target()),
                gain_life(controller_of(target()), 2),
            ])),
        Ability::activated(Cost::loyalty(-10)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
