// Generated from the card store by `just card header`: notes go below the end marker.
//! Attended Socialite {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! Alliance — Whenever another creature you control enters, this creature gets +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 93e8edc14968, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AttendedSocialite
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
