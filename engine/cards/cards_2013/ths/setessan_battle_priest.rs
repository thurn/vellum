// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Battle Priest {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! Heroic — Whenever you cast a spell that targets this creature, you gain 2 life.
// End of the generated card header.
// Provisional (unread 9402be2fad4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetessanBattlePriest
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&gain_life(you(), 2)),
    ])
    .card();
