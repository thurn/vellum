// Generated from the card store by `just card header`: notes go below the end marker.
//! Count Nefaria {6}{B}
//! Legendary Creature — Human Villain, 6/6
//!
//! This spell costs {3} less to cast if you've sacrificed a permanent this turn.
//! Flying
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::CountNefaria
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(3),
    ))
    .on_the_stack()
    .only_if(&SACRIFICED)])
    .card();
