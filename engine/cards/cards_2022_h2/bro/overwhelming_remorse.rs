// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Remorse {4}{B}
//! Instant
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
//! Exile target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 9c0945a393f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingRemorse
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            ))),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&exile(target())),
    ])
    .card();
