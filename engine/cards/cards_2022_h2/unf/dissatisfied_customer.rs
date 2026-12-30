// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissatisfied Customer {2}{B}
//! Creature — Vampire Guest, 2/1
//!
//! Flying, haste
//! When this creature enters, roll a six-sided die. If the result is 3 or less, you lose that much
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DissatisfiedCustomer
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[when_enters(&sequence(&[
        Effect::roll_d(6, &[]),
        if_then(
            Condition::Compare(Amount::ThatMany, Comparison::AtMost, Amount::Fixed(3)),
            &Effect::LoseLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dissatisfied Customer: a 3 costs 3 life")
            .rolls(&[3])
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[Card::DissatisfiedCustomer])
            .actions(&[
                ME.casts(Card::DissatisfiedCustomer),
                Resolve,
                Resolve,
                ME.life(17),
            ]),
        Scenario::new("Dissatisfied Customer: a 4 costs no life")
            .rolls(&[4])
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[Card::DissatisfiedCustomer])
            .actions(&[
                ME.casts(Card::DissatisfiedCustomer),
                Resolve,
                Resolve,
                ME.life(20),
            ]),
    ];
}
