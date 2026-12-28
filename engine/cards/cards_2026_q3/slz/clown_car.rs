// Generated from the card store by `just card header`: notes go below the end marker.
//! CLOWN CAR {X}
//! Artifact — Vehicle, 1/1
//!
//! WHEN THIS ENTERS, ROLL X SIX-SIDED DICE
//! FOR EACH ODD RESULT, CREATE A 1/1 WHITE CLOWN ROBOT ARTIFACT CREATURE TOKEN
//! FOR EACH EVEN RESULT, PUT A +1/+1 COUNTER ON CLOWN CAR
//! CREW 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: CLOWN CAR
static CLOWN_ROBOT: CardDef = Token::ClownRobotToken.card();

pub static CARD: CardDef = Printed::ClownCar
    .abilities(&[
        when_enters(&Effect::roll_dice(
            &Amount::X,
            6,
            &[
                each_odd(&[create_tokens_arriving(
                    you(),
                    &CLOWN_ROBOT,
                    Amount::ThatMany,
                    Arrival::NONE,
                )]),
                each_even(&[Effect::AddCounters {
                    objects: Objects::This,
                    kind: CounterKind::PlusOne,
                    count: Amount::ThatMany,
                }]),
            ],
        )),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&CLOWN_ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROBOT: &str = "Clown Robot Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Clown Car makes a Robot for each odd roll and grows for each even one")
            .rolls(&[1, 2, 3])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[Card::ClownCar])
            .actions(&[
                ME.casts(Card::ClownCar),
                ME.x(3),
                Resolve,
                Resolve,
                ME.controls(ROBOT, 2),
                ME.counters(Card::ClownCar, CounterKind::PlusOne, 1),
            ]),
        // Pixie Guide adds one die to the whole roll, not to each die of it.
        Scenario::new("Pixie Guide adds one die to Clown Car's roll and ignores the lowest")
            .interaction(&[Card::PixieGuide])
            .rolls(&[2, 3, 1, 4])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::PixieGuide],
            )
            .hand(P0, &[Card::ClownCar])
            .actions(&[
                ME.casts(Card::ClownCar),
                ME.x(3),
                Resolve,
                Resolve,
                ME.controls(ROBOT, 1),
                ME.counters(Card::ClownCar, CounterKind::PlusOne, 2),
            ]),
        // "Whenever you roll one or more dice" hears the roll once, not each die.
        Scenario::new("Brazen Dwarf triggers once for Clown Car's three dice")
            .interaction(&[Card::BrazenDwarf])
            .rolls(&[1, 2, 3])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::BrazenDwarf],
            )
            .hand(P0, &[Card::ClownCar])
            .actions(&[
                ME.casts(Card::ClownCar),
                ME.x(3),
                Resolve,
                Resolve,
                Resolve,
                THEM.life(19),
            ]),
    ];
}
