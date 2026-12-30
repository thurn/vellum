// Generated from the card store by `just card header`: notes go below the end marker.
//! Korvold, Gleeful Glutton {5}{B}{R}{G}
//! Legendary Creature — Dragon Noble, 4/4
//!
//! This spell costs {1} less to cast for each card type among permanents you've sacrificed this
//! turn.
//! Flying, trample, haste
//! Whenever Korvold deals combat damage to a player, put X +1/+1 counters on Korvold and draw X
//! cards, where X is the number of permanent types among cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "X, where X is the number of permanent types among cards in your graveyard."
const PERMANENT_TYPES: Amount =
    Amount::Distinct(Quality::PermanentType, &graveyard_of(&Players::You));

pub static CARD: CardDef = Printed::KorvoldGleefulGlutton
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::You,
            Tally::SacrificedTypes,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: PERMANENT_TYPES,
                },
                Effect::Draw {
                    player: you(),
                    count: PERMANENT_TYPES,
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
