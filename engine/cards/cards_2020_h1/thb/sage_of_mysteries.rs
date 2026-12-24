// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Mysteries {U}
//! Creature — Human Wizard, 0/2
//!
//! Constellation — Whenever an enchantment you control enters, target player mills two cards.
// End of the generated card header.
// Provisional (unread c2d3857ae3af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SageOfMysteries
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
