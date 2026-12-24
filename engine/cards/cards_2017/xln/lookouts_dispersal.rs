// Generated from the card store by `just card header`: notes go below the end marker.
//! Lookout's Dispersal {2}{U}
//! Instant
//!
//! This spell costs {1} less to cast if you control a Pirate.
//! Counter target spell unless its controller pays {4}.
// End of the generated card header.
// Provisional (unread a6f1f3b5abb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LookoutsDispersal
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
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{4}"))),
    ])
    .card();
