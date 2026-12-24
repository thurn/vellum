// Generated from the card store by `just card header`: notes go below the end marker.
//! Swaggering Corsair {2}{R}
//! Creature — Human Pirate, 2/2
//!
//! Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
// End of the generated card header.
// Provisional (unread 69f868c96d7c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwaggeringCorsair
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
