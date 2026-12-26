// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonrager's Slash {2}{R}
//! Instant
//!
//! This spell costs {2} less to cast if it's night.
//! Moonrager's Slash deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonragersSlash
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::ItIs(TimeOfDay::Night)),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
