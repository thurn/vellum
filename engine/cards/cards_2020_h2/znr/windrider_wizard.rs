// Generated from the card store by `just card header`: notes go below the end marker.
//! Windrider Wizard {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! Flying
//! Whenever you cast an instant, sorcery, or Wizard spell, you may draw a card. If you do, discard
//! a card.
// End of the generated card header.
// Provisional (unread 3ba6c24fb3ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
            Filter::Subtype(Subtype::Wizard),
        ])
    },
);

pub static CARD: CardDef = Printed::WindriderWizard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .card();
