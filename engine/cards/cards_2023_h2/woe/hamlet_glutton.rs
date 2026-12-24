// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamlet Glutton {5}{G}{G}
//! Creature — Giant, 6/6
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! This spell costs {2} less to cast if it's bargained.
//! Trample
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamletGlutton
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Paid(CastingKind::Bargain)),
        when_enters(&gain_life(you(), 3)),
    ])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
