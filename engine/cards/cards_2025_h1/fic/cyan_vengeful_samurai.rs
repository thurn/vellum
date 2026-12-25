// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyan, Vengeful Samurai {6}{W}
//! Legendary Creature — Human Samurai, 3/3
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
//! Double strike
//! Whenever one or more creature cards leave your graveyard, put a +1/+1 counter on Cyan.
// End of the generated card header.
// Provisional (unread 29d244c4ce91, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::CyanVengefulSamurai
        .keywords(Keywords::DOUBLE_STRIKE)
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
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
