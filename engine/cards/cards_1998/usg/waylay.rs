// Generated from the card store by `just card header`: notes go below the end marker.
//! Waylay {2}{W}
//! Instant
//!
//! Create three 2/2 white Knight creature tokens. Exile them at the beginning of the next cleanup
//! step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.card();

pub static CARD: CardDef = Printed::Waylay
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &KNIGHT, 3),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Cleanup, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card()
    .creating(&[&KNIGHT]);
