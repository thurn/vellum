// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Horror {4}{B}{B}
//! Creature — Horror, 2/2
//!
//! Flying
//! When this creature enters, target player discards two cards.
// End of the generated card header.
// Phase draft 5258b077a2be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalHorror
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();
