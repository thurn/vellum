// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenge {4}{W}{W}
//! Sorcery
//!
//! This spell costs {2} less to cast if a player attacked you during their last turn.
//! Destroy all creatures. You gain 1 life for each creature destroyed this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Avenge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::AttackedYouLastTurn(Players::EachPlayer)),
        Ability::spell().effect(&sequence(&[
            destroy(permanents(Filter::Types(Types::CREATURE))),
            Effect::GainLife {
                player: you(),
                amount: Amount::DestroyedThisWay,
            },
        ])),
    ])
    .card();
