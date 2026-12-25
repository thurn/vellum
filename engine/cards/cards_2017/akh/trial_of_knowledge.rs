// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Knowledge {3}{U}
//! Enchantment
//!
//! When this enchantment enters, draw three cards, then discard a card.
//! When a Cartouche you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread d17d392fc5cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Cartouche),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrialOfKnowledge
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), discard(you(), 1)])),
        Ability::triggered(&TRIGGER_0).effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
