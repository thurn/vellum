// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindsplice Apparatus {3}{U}
//! Artifact
//!
//! Flash
//! At the beginning of your upkeep, put an oil counter on this artifact.
//! Instant and sorcery spells you cast cost {1} less to cast for each oil counter on this artifact.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MindspliceApparatus
        .keywords(Keywords::FLASH)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Oil, 1)),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                SpellCost::LessBy(&Amount::Counters(Objects::This, CounterKind::Oil)),
            )),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
