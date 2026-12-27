// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcrazed Goblin {R}
//! Creature — Goblin Berserker, 2/2
//!
//! This creature can't attack unless an opponent has been dealt damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodcrazedGoblin
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Tally(Players::EachOpponent, Tally::DealtDamage, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
