// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatchery Sliver {1}{G}
//! Creature — Sliver, 2/2
//!
//! Replicate {1}{G} (When you cast this spell, copy it for each time you paid its replicate cost.)
//! Each Sliver spell you cast has replicate. The replicate cost is equal to its mana cost. (A copy
//! of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::HatcherySliver
    .casting(&[CastingOption::Replicate {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::rule_change(&RuleChange::spells_have_replicate(Filter::Subtype(
            Subtype::Sliver,
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
