// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistmeadow Council {4}{G}
//! Creature — Kithkin Advisor, 4/3
//!
//! This spell costs {1} less to cast if you control a Kithkin.
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread e785387e87fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistmeadowCouncil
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
                    Filter::Subtype(Subtype::Kithkin),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        when_enters(&draw(you(), 1)),
    ])
    .card();
