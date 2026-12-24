// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivious Bookworm {G}{U}
//! Creature — Human Wizard, 2/3
//!
//! At the beginning of your end step, you may draw a card. If you do, discard a card unless a
//! permanent entered the battlefield face down under your control this turn or you turned a
//! permanent face up this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObliviousBookworm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(
                Condition::Did,
                &if_then(
                    Condition::Not(&Condition::FaceDownPlay(Players::You)),
                    &discard(you(), 1),
                ),
            ),
        ])),
    ])
    .card();
