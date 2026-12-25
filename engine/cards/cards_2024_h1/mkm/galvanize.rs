// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanize {1}{R}
//! Instant
//!
//! Galvanize deals 3 damage to target creature. If you've drawn two or more cards this turn,
//! Galvanize deals 5 damage to that creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DREW_TWO: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::Galvanize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &DREW_TWO,
                then: &Amount::Fixed(5),
                otherwise: &Amount::Fixed(3),
            },
        })])
    .card();
