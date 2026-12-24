// Generated from the card store by `just card header`: notes go below the end marker.
//! Domri, City Smasher {4}{R}{G}
//! Legendary Planeswalker — Domri, loyalty 4
//!
//! +2: Creatures you control get +1/+1 and gain haste until end of turn.
//! −3: Domri deals 3 damage to any target.
//! −8: Put three +1/+1 counters on each creature you control. Those creatures gain trample until
//! end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DomriCitySmasher
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                3,
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
