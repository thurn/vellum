// Generated from the card store by `just card header`: notes go below the end marker.
//! Team Transmitter {3}
//! Artifact
//!
//! Whenever a Hero you control enters, you gain 1 life.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 85581cf558bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TeamTransmitter
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
