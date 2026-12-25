// Generated from the card store by `just card header`: notes go below the end marker.
//! Feign Death {B}
//! Instant
//!
//! Until end of turn, target creature gains "When this creature dies, return it to the battlefield
//! tapped under its owner's control with a +1/+1 counter on it."
// End of the generated card header.
// Provisional (unread 66077eb2353b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::FeignDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
