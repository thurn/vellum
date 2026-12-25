// Generated from the card store by `just card header`: notes go below the end marker.
//! Disinformation Campaign {1}{U}{B}
//! Enchantment
//!
//! When this enchantment enters, you draw a card and each opponent discards a card.
//! Whenever you surveil, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread 465a671ddf8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisinformationCampaign
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), discard(each_opponent(), 1)])),
        Ability::triggered(&Trigger::surveils(Players::You)).effect(&return_to_hand(this())),
    ])
    .wordings(&[
        Wording::of(0).says_you().joined(&[Join::And]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
