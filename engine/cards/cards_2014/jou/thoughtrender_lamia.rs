// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtrender Lamia {4}{B}{B}
//! Enchantment Creature — Lamia, 5/3
//!
//! Constellation — Whenever this creature or another enchantment you control enters, each opponent
//! discards a card.
// End of the generated card header.
// Provisional (unread 2cd191a1b493, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThoughtrenderLamia
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&discard(each_opponent(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
