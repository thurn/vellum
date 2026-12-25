// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Sleuth {2}{W}
//! Creature — Angel Advisor, 2/3
//!
//! Flying
//! Whenever another permanent you control leaves the battlefield, if it had counters on it,
//! investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread 3b21f8f02821, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::AngelicSleuth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Leaves,
                vellum_card::Subject::Another(Filter::Whose(&Players::You)),
            )
        },
    )
    .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
    .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
