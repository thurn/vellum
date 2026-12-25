// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Pyrosurfer {1}{R}
//! Creature — Human Scout, 2/2
//!
//! Haste
//! Landfall — Whenever a land you control enters, this creature gains battle cry until end of turn.
//! (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.
//! Each instance of battle cry triggers separately.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RecklessPyrosurfer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::battle_cry()])
    .card();
