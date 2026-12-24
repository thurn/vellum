// Generated from the card store by `just card header`: notes go below the end marker.
//! Social Climber {2}{G}
//! Creature — Human Druid, 3/2
//!
//! Alliance — Whenever another creature you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 9d224650c546, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SocialClimber
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
