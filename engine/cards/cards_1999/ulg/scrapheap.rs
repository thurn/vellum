// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapheap {3}
//! Artifact
//!
//! Whenever an artifact or enchantment is put into your graveyard from the battlefield, you gain 1
//! life.
// End of the generated card header.
// Provisional (unread 0e5b1aab4fab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::ENCHANTMENT),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::Scrapheap
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
