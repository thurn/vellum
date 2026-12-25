// Generated from the card store by `just card header`: notes go below the end marker.
//! Supernatural Stamina {B}
//! Instant
//!
//! Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to
//! the battlefield tapped under its owner's control."
// End of the generated card header.
// Provisional (unread 6b5650365a93, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SupernaturalStamina
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
