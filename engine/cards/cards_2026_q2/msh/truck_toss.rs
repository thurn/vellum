// Generated from the card store by `just card header`: notes go below the end marker.
//! Truck Toss {2}{R}{R}
//! Instant
//!
//! This spell costs {2} less to cast if you control a Vehicle.
//! Truck Toss deals 4 damage to any target.
// End of the generated card header.
// Provisional (unread 654f1cc41699, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TruckToss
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
                    Filter::Subtype(Subtype::Vehicle),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
    ])
    .card();
