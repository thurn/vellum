// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Confrontation {4}{W}
//! Instant
//!
//! This spell costs {1} less to cast for each opponent you're attacking.
//! Exile target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::OPPONENTS_YOU_ARE_ATTACKING;

pub static CARD: CardDef = Printed::AstralConfrontation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&OPPONENTS_YOU_ARE_ATTACKING),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&exile(target())),
    ])
    .card();
