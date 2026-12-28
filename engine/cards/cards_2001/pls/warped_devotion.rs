// Generated from the card store by `just card header`: notes go below the end marker.
//! Warped Devotion {2}{B}
//! Enchantment
//!
//! Whenever a permanent is returned to a player's hand, that player discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;
pub static CARD: CardDef = Printed::WarpedDevotion
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::ReturnedToHand,
        Subject::A(Filter::Any),
    ))
    .effect(&discard(Players::OwnerOf(Objects::TriggeredOn), 1))])
    .card();
