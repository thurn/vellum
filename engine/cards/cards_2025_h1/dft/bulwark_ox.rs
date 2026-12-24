// Generated from the card store by `just card header`: notes go below the end marker.
//! Bulwark Ox {1}{W}
//! Creature — Ox Mount, 2/2
//!
//! Whenever this creature attacks while saddled, put a +1/+1 counter on target creature.
//! Sacrifice this creature: Creatures you control with counters on them gain hexproof and
//! indestructible until end of turn.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BulwarkOx
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::saddle(1),
    ])
    .card();
