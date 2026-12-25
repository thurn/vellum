// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Knowledge {3}{U}
//! Enchantment
//!
//! When this enchantment enters, draw three cards, then discard a card.
//! When a Cartouche you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread ddcf5a937da5, proof, rulings, ui): `just set debt` says what is left to settle.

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
        when_enters(&sequence(&[draw(you(), 3), discard(you(), 1)]))
            .joined(&[vellum_card::Join::Then]),
        Ability::triggered(&TRIGGER_0).effect(&return_to_hand(this())),
    ])
    .card();
