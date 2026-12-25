// Generated from the card store by `just card header`: notes go below the end marker.
//! Divide by Zero {2}{U}
//! Instant
//!
//! Return target spell or permanent with mana value 1 or greater to its owner's hand.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 9169b09cccb6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivideByZero
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrPermanent,
            mana_value_at_least(1),
        ))
        .effect(&sequence(&[return_to_hand(target()), learn()]))])
    .card();
