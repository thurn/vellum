// Generated from the card store by `just card header`: notes go below the end marker.
//! Circuits Act {2}{R}
//! Sorcery
//!
//! Roll three six-sided dice. For each different result, create a 1/1 white Clown Robot artifact
//! creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Circuits Act
static CLOWN_ROBOT: CardDef = Token::ClownRobotToken.card();

pub static CARD: CardDef = Printed::CircuitsAct
    .abilities(&[Ability::spell().effect(&Effect::roll_dice(
        &Amount::Fixed(3),
        6,
        &[each_result(
            0,
            u8::MAX,
            &[create_tokens_arriving(
                you(),
                &CLOWN_ROBOT,
                Amount::DistinctDieResults,
                Arrival::NONE,
            )],
        )],
    ))])
    .card()
    .creating(&[&CLOWN_ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROBOT: &str = "Clown Robot Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Circuits Act makes one Robot for each different result")
            .rolls(&[1, 4, 4])
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[Card::CircuitsAct])
            .actions(&[ME.casts(Card::CircuitsAct), Resolve, ME.controls(ROBOT, 2)]),
        Scenario::new("Circuits Act makes three Robots for three different results")
            .rolls(&[1, 4, 5])
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[Card::CircuitsAct])
            .actions(&[ME.casts(Card::CircuitsAct), Resolve, ME.controls(ROBOT, 3)]),
        Scenario::new("Circuits Act makes one Robot for three equal results")
            .rolls(&[5, 5, 5])
            .battlefield(P0, &[Card::Mountain; 3])
            .hand(P0, &[Card::CircuitsAct])
            .actions(&[ME.casts(Card::CircuitsAct), Resolve, ME.controls(ROBOT, 1)]),
        Scenario::new("Circuits Act does not count the result Pixie Guide ignores")
            .interaction(&[Card::PixieGuide])
            .rolls(&[1, 4, 4, 4])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::PixieGuide,
                ],
            )
            .hand(P0, &[Card::CircuitsAct])
            .actions(&[ME.casts(Card::CircuitsAct), Resolve, ME.controls(ROBOT, 1)]),
    ];
}
