// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Horror {4}{B}{B}
//! Creature — Horror, 2/2
//!
//! Flying
//! When this creature enters, target player discards two cards.
// End of the generated card header.
// Provisional (unread 5258b077a2be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalHorror
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();
