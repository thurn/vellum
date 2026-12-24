// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Devourer {4}{U}
//! Enchantment Creature — Elemental, 2/6
//!
//! Constellation — Whenever this creature or another enchantment you control enters, target player
//! mills two cards.
// End of the generated card header.
// Provisional (unread 176521a52abd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThassasDevourer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
