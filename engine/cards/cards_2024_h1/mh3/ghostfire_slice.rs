// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostfire Slice {2}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! This spell costs {2} less to cast if an opponent controls a multicolored permanent.
//! Ghostfire Slice deals 4 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostfireSlice
    .keywords(Keywords::DEVOID)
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
                filter: Filter::All(&[Filter::Whose(&Players::EachOpponent), Filter::Multicolored]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
    ])
    .card();
