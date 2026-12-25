// Generated from the card store by `just card header`: notes go below the end marker.
//! Igneous Elemental {4}{R}{R}
//! Creature — Elemental, 4/3
//!
//! This spell costs {2} less to cast if there is a land card in your graveyard.
//! When this creature enters, you may have it deal 2 damage to target creature.
// End of the generated card header.
// Provisional (unread 164f4f085edf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgneousElemental
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
            )),
    ])
    .card();
