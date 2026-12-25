// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreaded Bat-Cloud {4}{B}
//! Creature — Bat, 4/2
//!
//! This spell costs {3} less to cast if a creature died this turn.
//! Flying, deathtouch
// End of the generated card header.
// Provisional (unread 7d2a52335ddb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadedBatCloud
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(3),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
