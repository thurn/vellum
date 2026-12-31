// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Turtle {1}{G}{G}
//! Creature — Turtle, 2/4
//!
//! This creature can't attack if it attacked during your last turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantTurtle
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Is(
        Objects::This,
        Filter::AttackedDuringYourLastTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
