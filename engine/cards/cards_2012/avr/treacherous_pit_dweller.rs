// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Pit-Dweller {B}{B}
//! Creature — Demon, 4/3
//!
//! When this creature enters from a graveyard, target opponent gains control of it.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_FROM_GRAVEYARD: Trigger = Trigger::of(
    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
    vellum_card::Subject::This,
);

pub static CARD: CardDef = Printed::TreacherousPitDweller
    .abilities(&[
        Ability::triggered(&ENTERS_FROM_GRAVEYARD)
            .target(&TargetSpec::opponent())
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
        Ability::undying(),
    ])
    .card();
