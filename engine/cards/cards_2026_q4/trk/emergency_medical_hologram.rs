// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Medical Hologram {W}
//! Artifact Creature — Illusion Doctor, 0/1
//!
//! When this creature enters, put a +1/+1 counter on target creature. You gain 1 life.
// End of the generated card header.
// Phase draft 52e8e20df266: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmergencyMedicalHologram
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            gain_life(you(), 1),
        ]))])
    .card();
