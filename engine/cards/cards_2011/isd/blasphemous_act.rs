// Generated from the card store by `just card header`: notes go below the end marker.
//! Blasphemous Act {8}{R}
//! Sorcery
//!
//! This spell costs {1} less to cast for each creature on the battlefield.
//! Blasphemous Act deals 13 damage to each creature.
// End of the generated card header.
// Provisional (unread 4c573bd82f17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlasphemousAct
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::Types(Types::CREATURE)))),
        ))
        .on_the_stack(),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(13),
        }),
    ])
    .card();
