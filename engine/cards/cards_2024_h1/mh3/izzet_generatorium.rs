// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Generatorium {U}{R}
//! Artifact
//!
//! If you would get one or more {E} (energy counters), you get that many plus one {E} instead.
//! {T}: Draw a card. Activate only if you've paid or lost four or more {E} this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPENT_FOUR_ENERGY: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::EnergyPaidOrLost, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::IzzetGeneratorium
    .abilities(&[
        Ability::replacing(&Replacement::counters_got(
            Players::You,
            CounterKind::Energy,
            Rewrite::Plus(1),
        )),
        Ability::activated(Cost::TAP)
            .only_if(&SPENT_FOUR_ENERGY)
            .effect(&draw(you(), 1)),
    ])
    .card();
