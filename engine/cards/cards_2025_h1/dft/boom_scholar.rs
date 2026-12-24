// Generated from the card store by `just card header`: notes go below the end marker.
//! Boom Scholar {1}{R}{G}
//! Creature — Goblin Advisor, 3/3
//!
//! Exhaust abilities of other permanents you control cost {2} less to activate.
//! Exhaust — {4}{R}{G}: Creatures and Vehicles you control gain trample until end of turn. Put two
//! +1/+1 counters on this creature. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoomScholar
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Others(yours()),
                mana_abilities: true,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Exhaust,
                targeting: None,
            },
        )),
        Ability::activated(Cost::mana(mana("{4}{R}{G}")))
            .effect(&sequence(&[
                modify(
                    permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Vehicle),
                        ]),
                        yours(),
                    ])),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
                add_counters(this(), CounterKind::PlusOne, 2),
            ]))
            .exhaust(),
    ])
    .card();
