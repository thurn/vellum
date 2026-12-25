// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Wave {2}{U}
//! Instant
//!
//! Create a 5/5 blue Wall creature token with defender. Sacrifice it at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (unread cdc087f57143, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tidal Wave
static WALL: CardDef = Token::WallToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::TidalWave
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &WALL, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&WALL]);
