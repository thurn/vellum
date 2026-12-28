// Generated from the card store by `just card header`: notes go below the end marker.
//! Catalyst Stone {2}
//! Artifact
//!
//! Flashback costs you pay cost {2} less.
//! Flashback costs your opponents pay cost {2} more.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatalystStone
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessForKind(CastingKind::Flashback, 2),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::MoreForKind(CastingKind::Flashback, 2),
        )),
    ])
    .card();
