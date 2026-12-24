// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Scribe {2}{U}
//! Creature — Human Monk, 2/1
//!
//! {U}, {T}: Draw a card, then discard a card.
//! Whenever you cast a noncreature spell, untap this creature.
// End of the generated card header.
// Provisional (unread f2addd57cefa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrScribe
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&Effect::Untap(this())),
    ])
    .card();
