// Generated from the card store by `just card header`: notes go below the end marker.
//! Perimeter Captain {W}
//! Creature — Human Soldier, 0/4
//!
//! Defender
//! Whenever a creature you control with defender blocks, you may gain 2 life.
// End of the generated card header.
// Provisional (unread 2fe65c549285, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Blocks { what: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::DEFENDER),
    ])),
);

pub static CARD: CardDef = Printed::PerimeterCaptain
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 2)))])
    .card();
