// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Alert! {2}{R}
//! Instant
//!
//! This spell costs {2} less to cast if a creature is attacking you.
//! Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedAlert
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AttackingPlayer(&Players::You),
        ])))),
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
