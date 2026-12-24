// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind's Eye {5}
//! Artifact
//!
//! Whenever an opponent draws a card, you may pay {1}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 3ebafc6cba9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindsEye
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) }).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
