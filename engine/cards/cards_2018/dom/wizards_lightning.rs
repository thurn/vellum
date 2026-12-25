// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizard's Lightning {2}{R}
//! Instant
//!
//! This spell costs {2} less to cast if you control a Wizard.
//! Wizard's Lightning deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread c3c2c923fe58, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizardsLightning
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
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
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
