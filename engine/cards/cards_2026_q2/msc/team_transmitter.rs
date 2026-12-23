// Generated from the card store by `just card header`: notes go below the end marker.
//! Team Transmitter {3}
//! Artifact
//!
//! Whenever a Hero you control enters, you gain 1 life.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 85581cf558bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
