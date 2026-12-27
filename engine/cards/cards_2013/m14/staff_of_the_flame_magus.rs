// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of the Flame Magus {3}
//! Artifact
//!
//! Whenever you cast a red spell or a Mountain you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 14c7f1f00396, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = gain_life(you(), 1);
const EVENT_TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Mountain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StaffOfTheFlameMagus
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&EVENT_TRIGGER_1)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
