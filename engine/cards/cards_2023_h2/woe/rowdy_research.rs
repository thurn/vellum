// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowdy Research {6}{U}
//! Instant
//!
//! This spell costs {1} less to cast for each creature that attacked this turn.
//! Draw three cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RowdyResearch
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::EachPlayer,
            Tally::CreaturesAttacked,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        Ability::spell().effect(&draw(you(), 3)),
    ])
    .card();
