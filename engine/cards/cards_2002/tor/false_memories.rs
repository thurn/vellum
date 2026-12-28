// Generated from the card store by `just card header`: notes go below the end marker.
//! False Memories {1}{U}
//! Instant
//!
//! Mill seven cards. At the beginning of the next end step, exile seven cards from your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseMemories
    .abilities(&[
        Ability::spell().effect(&sequence(&[mill(you(), 7), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                choose_cards_among(you(), graveyard_of(&Players::You), 7),
                exile(those()),
            ]),
        ),
    ])
    .card();
