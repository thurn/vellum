// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Words {2}{U}
//! Sorcery
//!
//! This spell costs {1} less to cast if you control a creature with flying.
//! Draw two cards.
// End of the generated card header.
// Provisional (unread 82fe9971a648, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedWords
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .card();
