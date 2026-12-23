// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Modulation {1}{U}
//! Instant
//!
//! This spell costs {1} less to cast during your turn.
//! Tap target artifact or creature.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MentalModulation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::TurnOf(Players::You)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            )))
            .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)])),
    ])
    .card();
