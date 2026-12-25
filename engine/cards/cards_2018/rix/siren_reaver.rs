// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren Reaver {3}{U}
//! Creature — Siren Pirate, 3/2
//!
//! Raid — This spell costs {1} less to cast if you attacked this turn.
//! Flying
// End of the generated card header.
// Provisional (unread a0fa2ab3f4f5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SirenReaver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(1),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
