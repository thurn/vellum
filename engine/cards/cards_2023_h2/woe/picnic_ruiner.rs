// Generated from the card store by `just card header`: notes go below the end marker.
//! Picnic Ruiner {1}{R}
//! Creature — Goblin Rogue, 2/2
//!
//! Whenever this creature attacks while you control a creature with power 4 or greater, this
//! creature gains double strike until end of turn.
//!
//! Stolen Goodies {3}{G}
//! Sorcery — Adventure
//!
//! Distribute three +1/+1 counters among any number of target creatures you control.
// End of the generated card header.
// Phase draft b6c8e86b245a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PicnicRuiner,
    PrintedShape::PicnicRuiner,
    &[
        Printed::PicnicRuiner.abilities(&[Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ))]),
        Printed::StolenGoodies.abilities(&[Ability::spell()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .range(0, 3),
            )
            .effect(&distribute_counters(CounterKind::PlusOne, 3))]),
    ],
);
