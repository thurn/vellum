// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Dragonstorm {1}{U}
//! Enchantment
//!
//! When this enchantment enters, draw two cards, then discard a card.
//! When a Dragon you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
);

pub static CARD: CardDef = Printed::RoilingDragonstorm
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::triggered(&DRAGON_ENTERS).effect(&return_to_hand(this())),
    ])
    .card();
