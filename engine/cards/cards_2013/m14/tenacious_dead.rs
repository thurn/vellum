// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenacious Dead {B}
//! Creature — Skeleton Warrior, 1/1
//!
//! When this creature dies, you may pay {1}{B}. If you do, return it to the battlefield tapped
//! under its owner's control.
// End of the generated card header.
// Provisional (unread 78b9f41a2d98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TenaciousDead
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may_pay(you(), mana("{1}{B}")),
        if_then(
            if_you_do(),
            &put_onto_battlefield(&PutOnto {
                objects: Objects::TriggeredOnIn(Zone::Graveyard),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ]))])
    .card();
