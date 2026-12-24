// Generated from the card store by `just card header`: notes go below the end marker.
//! Pious Wayfarer {W}
//! Creature — Human Scout, 1/2
//!
//! Constellation — Whenever an enchantment you control enters, target creature gets +1/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 425e3ad0eaa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PiousWayfarer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
