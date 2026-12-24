// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Revelation {3}{W}{W}{W}
//! Sorcery
//!
//! This spell costs {3} less to cast if there are ten or more nonland permanents on the
//! battlefield.
//! Destroy all nonland permanents.
// End of the generated card header.
// Provisional (unread 2ceffadd859d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourOfRevelation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(3),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(10),
        )),
        Ability::spell().effect(&destroy(permanents(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))),
    ])
    .card();
