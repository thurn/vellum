// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Stomp {2}{G}
//! Sorcery
//!
//! This spell costs {2} less to cast if it targets a Dinosaur you control.
//! Put a +1/+1 counter on target creature you control. Then that creature fights target creature
//! you don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 405412b90992, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageStomp
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Dinosaur),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                fight(nth_target(0), nth_target(1)),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::StopThen])
            .refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
    ])
    .card();
