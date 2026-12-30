//! What of a game a condition of a static ability reads.
//!
//! Implements: none. The parent module evaluates the conditions.

use vellum_card::Condition;

use super::{
    Counted, asked_of_top, asks_step, asks_turn, compares, mentions_attacking, mentions_block,
    mentions_counter, mentions_entered, mentions_tapped, reads_filter,
};
use crate::static_ability::Inputs;

/// What `condition`, an "as long as" or a state trigger's condition, reads that no layer writes.
pub(in crate::static_ability) fn inputs_read(condition: &Condition) -> Inputs {
    let compared = |read: fn(&Counted) -> bool| compares(condition, &read);
    [
        (
            compared(|n| matches!(n, Counted::Counters(_) | Counted::AllCounters)),
            Inputs::COUNTERS,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::Life
                        | Counted::LifeTimes(_)
                        | Counted::LowestOpposingLife
                        | Counted::AtLife(_)
                )
            }),
            Inputs::LIFE,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::PlayerCounters(_) | Counted::MostOpposingCounters(_)
                )
            }),
            Inputs::PLAYER_COUNTERS,
        ),
        (
            compared(|n| matches!(n, Counted::UnspentMana(_))),
            Inputs::UNSPENT_MANA,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::Hand | Counted::FewestOpposingHand | Counted::MostOpposingHand
                )
            }),
            Inputs::HAND,
        ),
        (
            compared(|n| matches!(n, Counted::Library | Counted::SmallestLibrary))
                || condition.any(&|c| asked_of_top(c).is_some()),
            Inputs::LIBRARY,
        ),
        (
            compared(|n| matches!(n, Counted::ExiledWithThisTypes | Counted::ExiledWithThis(_))),
            Inputs::LINKED,
        ),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::GraveyardCards(..)
                        | Counted::MostOpposingGraveyard(_)
                        | Counted::GraveyardTypes(_)
                        | Counted::GraveyardManaValues(_)
                )
            }),
            Inputs::GRAVEYARDS,
        ),
        (
            compared(|n| matches!(n, Counted::ExiledCards | Counted::OwnedInExile(..))),
            Inputs::EXILE,
        ),
        (reads_filter(condition, mentions_tapped), Inputs::TAPPED),
        (
            reads_filter(condition, mentions_counter),
            Inputs::ANY_COUNTERS,
        ),
        (
            asks_turn(condition) || reads_filter(condition, mentions_entered),
            Inputs::TURN,
        ),
        (asks_step(condition), Inputs::STEP),
        (
            compared(|n| {
                matches!(
                    n,
                    Counted::CounterKinds(_) | Counted::CountersOn(..) | Counted::CountersAmong(_)
                )
            }),
            Inputs::ANY_COUNTERS,
        ),
        (
            reads_filter(condition, mentions_attacking)
                || condition.any(&|c| {
                    matches!(
                        c,
                        Condition::AttackingAlone(_) | Condition::AttackingThatPlayerAlone(_)
                    )
                }),
            Inputs::ATTACKERS,
        ),
        (reads_filter(condition, mentions_block), Inputs::BLOCKS),
    ]
    .into_iter()
    .filter(|&(reads, _)| reads)
    .fold(Inputs::NONE, |inputs, (_, input)| inputs.union(input))
}
