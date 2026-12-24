// Generated from the card store by `just card header`: notes go below the end marker.
//! Of One Mind {2}{U}
//! Sorcery
//!
//! This spell costs {2} less to cast if you control a Human creature and a non-Human creature.
//! Draw two cards.
// End of the generated card header.
// Provisional (unread 43bf22cf8444, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OfOneMind
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::All(&[
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Human),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Human)),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .card();
