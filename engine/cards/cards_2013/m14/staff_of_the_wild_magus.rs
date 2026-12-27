// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of the Wild Magus {3}
//! Artifact
//!
//! Whenever you cast a green spell or a Forest you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 6fa32f0b6537, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = gain_life(you(), 1);
const EVENT_TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StaffOfTheWildMagus
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&EVENT_TRIGGER_1)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
