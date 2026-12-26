// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of the Grave {1}{B}
//! Instant
//!
//! Return to your hand all cards in your graveyard that you cycled or discarded this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowOfTheGrave
    .abilities(&[Ability::spell().effect(&return_to_hand(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::DiscardedByYouThisTurn,
    )))])
    .card();
