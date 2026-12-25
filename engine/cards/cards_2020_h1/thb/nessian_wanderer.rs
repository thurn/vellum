// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Wanderer {1}{G}
//! Creature — Satyr Scout, 1/3
//!
//! Constellation — Whenever an enchantment you control enters, look at the top three cards of your
//! library. You may reveal a land card from among them and put that card into your hand. Put the
//! rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 28f329761193, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NessianWanderer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&dig(
        you(),
        3,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::LAND))),
        LibraryOrder::Random,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
