// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Epiphany {3}{U}{U}
//! Instant
//!
//! This spell costs {1} less to cast if you control a Wizard.
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneEpiphany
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
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell().effect(&draw(you(), 3)),
    ])
    .card();
