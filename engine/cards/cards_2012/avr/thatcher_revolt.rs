// Generated from the card store by `just card header`: notes go below the end marker.
//! Thatcher Revolt {2}{R}
//! Sorcery
//!
//! Create three 1/1 red Human creature tokens with haste. Sacrifice those tokens at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN: CardDef = Token::HumanToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::ThatcherRevolt
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &HUMAN, 3),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&HUMAN]);
