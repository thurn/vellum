// Generated from the card store by `just card header`: notes go below the end marker.
//! Johann's Stopgap {3}{U}
//! Sorcery
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! This spell costs {2} less to cast if it's bargained.
//! Return target nonland permanent to its owner's hand. Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JohannsStopgap
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Paid(CastingKind::Bargain)),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
