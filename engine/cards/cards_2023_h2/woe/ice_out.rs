// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Out {1}{U}{U}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! This spell costs {1} less to cast if it's bargained.
//! Counter target spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceOut
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Paid(CastingKind::Bargain)),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
