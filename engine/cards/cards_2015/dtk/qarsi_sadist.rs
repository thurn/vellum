// Generated from the card store by `just card header`: notes go below the end marker.
//! Qarsi Sadist {1}{B}
//! Creature — Human Cleric, 1/3
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 0bcf274e1bba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QarsiSadist
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
