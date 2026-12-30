// Generated from the card store by `just card header`: notes go below the end marker.
//! Clowning Around {1}{W}
//! Sorcery
//!
//! Create two 1/1 white Clown Robot artifact creature tokens, then roll a six-sided die. If the
//! result is equal to or less than the number of Robots you control, create a 1/1 white Clown Robot
//! artifact creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Clowning Around
static CLOWN_ROBOT: CardDef = Token::ClownRobotToken.card();

pub static CARD: CardDef = Printed::ClowningAround
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &CLOWN_ROBOT, 2),
        Effect::roll_d(6, &[]),
        if_then(
            Condition::Compare(
                Amount::ThatMany,
                Comparison::AtMost,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Robot),
                    Filter::Whose(&Players::You),
                ]))),
            ),
            &create_tokens(you(), &CLOWN_ROBOT, 1),
        ),
    ]))])
    .card()
    .creating(&[&CLOWN_ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROBOT: &str = "Clown Robot Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Clowning Around: a 2 counts both new Robots and makes a third")
            .rolls(&[2])
            .battlefield(P0, &[Card::Plains; 2])
            .hand(P0, &[Card::ClowningAround])
            .actions(&[
                ME.casts(Card::ClowningAround),
                Resolve,
                ME.controls(ROBOT, 3),
            ]),
        Scenario::new("Clowning Around: a 3 does not count an opposing Robot")
            .interaction(&[Card::OneClownBand])
            .rolls(&[3])
            .battlefield(P0, &[Card::Plains; 2])
            .battlefield(P1, &[Card::OneClownBand])
            .hand(P0, &[Card::ClowningAround])
            .actions(&[
                ME.casts(Card::ClowningAround),
                Resolve,
                ME.controls(ROBOT, 2),
            ]),
        Scenario::new("Clowning Around: a 3 counts a Robot you already had")
            .interaction(&[Card::OneClownBand])
            .rolls(&[3])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::OneClownBand])
            .hand(P0, &[Card::ClowningAround])
            .actions(&[
                ME.casts(Card::ClowningAround),
                Resolve,
                ME.controls(ROBOT, 3),
            ]),
    ];
}
