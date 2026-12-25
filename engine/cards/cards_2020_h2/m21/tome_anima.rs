// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Anima {3}{U}
//! Creature — Spirit, 3/3
//!
//! This creature can't be blocked as long as you've drawn two or more cards this turn.
// End of the generated card header.
// Provisional (unread b2a496af77cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeAnima
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(2),
    ))])
    .card();
