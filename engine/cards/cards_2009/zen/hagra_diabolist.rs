// Generated from the card store by `just card header`: notes go below the end marker.
//! Hagra Diabolist {4}{B}
//! Creature — Ogre Shaman Ally, 3/2
//!
//! Whenever this creature or another Ally you control enters, you may have target player lose life
//! equal to the number of Allies you control.
// End of the generated card header.
// Phase draft 880e741689db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HagraDiabolist
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&may(
            you(),
            &Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ))])
    .card();
