// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud Cover {2}{W}{U}
//! Enchantment
//!
//! Whenever another permanent you control becomes the target of a spell or ability an opponent
//! controls, you may return that permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 9b68883772ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudCover
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTarget,
                vellum_card::Subject::Another(Filter::Whose(&Players::You)),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&may(you(), &return_to_hand(that_card())))])
    .card();
