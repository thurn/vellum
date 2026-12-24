// Generated from the card store by `just card header`: notes go below the end marker.
//! Marionette Master {4}{B}{B}
//! Creature — Human Artificer, 1/3
//!
//! Fabricate 3 (When this creature enters, put three +1/+1 counters on it or create three 1/1
//! colorless Servo artifact creature tokens.)
//! Whenever an artifact you control is put into a graveyard from the battlefield, target opponent
//! loses life equal to this creature's power.
// End of the generated card header.
// Phase draft e83fcd81a7d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MarionetteMaster
    .abilities(&[
        fabricate(3),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card()
    .creating(&[&SERVO]);
