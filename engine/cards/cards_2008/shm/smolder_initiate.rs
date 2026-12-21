// Generated from the card store by `just card header`: notes go below the end marker.
//! Smolder Initiate {B}
//! Creature — Elemental Shaman, 1/1
//!
//! Whenever a player casts a black spell, you may pay {1}. If you do, target player loses 1 life.
// End of the generated card header.
// Phase draft 8f312e43a1b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderInitiate
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::BLACK),
    ))
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &lose_life(target_player(), 1)),
    ]))])
    .card();
