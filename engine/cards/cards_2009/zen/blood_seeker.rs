// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Seeker {1}{B}
//! Creature — Vampire Shaman, 1/1
//!
//! Whenever a creature an opponent controls enters, you may have that player lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::BloodSeeker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &lose_life(that_player(), 1)))])
    .card();
