// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Mourncaller {2}{G}
//! Creature — Kithkin Scout, 2/2
//!
//! Whenever an attacking Kithkin or Elf is put into your graveyard from the battlefield, you may
//! draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Attacking,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Kithkin),
            Filter::Subtype(Subtype::Elf),
        ]),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::KithkinMourncaller
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
