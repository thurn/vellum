// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain 101 {1}{B}
//! Instant
//!
//! Until end of turn, target creature gains deathtouch and "When this creature dies, return it to
//! the battlefield tapped under its owner's control."
// End of the generated card header.
// Provisional (unread e2fac8d0e2b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Pain101
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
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
