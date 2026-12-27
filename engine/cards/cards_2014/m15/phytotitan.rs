// Generated from the card store by `just card header`: notes go below the end marker.
//! Phytotitan {4}{G}{G}
//! Creature — Plant Elemental, 7/2
//!
//! When this creature dies, return it to the battlefield tapped under its owner's control at the
//! beginning of their next upkeep.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Phytotitan
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(
            &Trigger::step(TurnStep::Upkeep, Players::OwnerOf(Objects::Carried)).next(),
        )
        .effect(&put_onto_battlefield(&PutOnto {
            objects: carried_object(),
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
