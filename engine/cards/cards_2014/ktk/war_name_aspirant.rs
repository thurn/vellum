// Generated from the card store by `just card header`: notes go below the end marker.
//! War-Name Aspirant {1}{R}
//! Creature — Human Warrior, 2/1
//!
//! Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
//! This creature can't be blocked by creatures with power 1 or less.
// End of the generated card header.
// Provisional (unread 33418c445fdf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarNameAspirant
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(1)),
        )),
    ])
    .card();
