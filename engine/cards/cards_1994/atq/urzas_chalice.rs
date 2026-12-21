// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Chalice {1}
//! Artifact
//!
//! Whenever a player casts an artifact spell, you may pay {1}. If you do, you gain 1 life.
// End of the generated card header.
// Phase draft 22c96d0adf49: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasChalice
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &gain_life(you(), 1)),
    ]))])
    .card();
